use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::ipc::Channel;
use tauri::State;

#[derive(Default, Clone)]
pub struct ProcessRegistry {
    children: Arc<Mutex<HashMap<String, Child>>>,
    stopped: Arc<Mutex<HashSet<String>>>,
}

#[derive(serde::Serialize, Clone)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum CommandEvent {
    Started {
        run_id: String,
        command_id: String,
        pid: Option<u32>,
    },
    Output {
        run_id: String,
        command_id: String,
        stream: String,
        text: String,
    },
    Finished {
        run_id: String,
        command_id: String,
        success: bool,
        stopped: bool,
        exit_code: Option<i32>,
        stdout_tail: String,
        stderr_tail: String,
        error: Option<String>,
    },
}

type EventSender = Arc<Mutex<Channel<CommandEvent>>>;

const OUTPUT_LIMIT: usize = 16_000;
const OUTPUT_BUFFER_BYTES: usize = OUTPUT_LIMIT * 4;
const OUTPUT_COMPACT_AT: usize = OUTPUT_BUFFER_BYTES * 2;

// 直行程式結束後，最多再等這麼久讓輸出讀取執行緒收尾。
// 有些指令（例如 `code .`）會把 stdout/stderr 管線交給已脫離的孫行程，
// 導致管線一直不關閉；若無上限地等待 join 會讓 UI 永遠停在「執行中」。
const READER_DRAIN_TIMEOUT: Duration = Duration::from_millis(400);

#[derive(Default)]
struct StreamTails {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn tail(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    if text.chars().count() <= OUTPUT_LIMIT {
        return text.into_owned();
    }
    text.chars()
        .rev()
        .take(OUTPUT_LIMIT)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

fn append_bounded(buffer: &mut Vec<u8>, chunk: &[u8]) {
    buffer.extend_from_slice(chunk);
    if buffer.len() > OUTPUT_COMPACT_AT {
        let excess = buffer.len() - OUTPUT_BUFFER_BYTES;
        buffer.drain(0..excess);
    }
}

fn send_event(sender: &EventSender, event: CommandEvent) {
    if let Ok(channel) = sender.lock() {
        let _ = channel.send(event);
    }
}

fn flush_output(
    sender: &EventSender,
    run_id: &str,
    command_id: &str,
    stream: &str,
    pending: &mut String,
) {
    if pending.is_empty() {
        return;
    }
    send_event(
        sender,
        CommandEvent::Output {
            run_id: run_id.to_string(),
            command_id: command_id.to_string(),
            stream: stream.to_string(),
            text: std::mem::take(pending),
        },
    );
}

fn spawn_stream_reader(
    pipe: impl Read + Send + 'static,
    stream: &'static str,
    run_id: String,
    command_id: String,
    events: EventSender,
    tails: Arc<Mutex<StreamTails>>,
    remaining: Arc<AtomicUsize>,
    finished: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(pipe);
        let mut line = Vec::new();
        let mut pending = String::new();
        let mut last_flush = Instant::now();

        loop {
            line.clear();
            match reader.read_until(b'\n', &mut line) {
                Ok(0) => break,
                Ok(_) => {
                    // 行程已判定結束（管線被脫離的孫行程佔住），不再送出遲到的輸出。
                    if finished.load(Ordering::Relaxed) {
                        break;
                    }
                    let text = String::from_utf8_lossy(&line).into_owned();
                    if let Ok(mut tails) = tails.lock() {
                        let target = if stream == "stdout" {
                            &mut tails.stdout
                        } else {
                            &mut tails.stderr
                        };
                        append_bounded(target, text.as_bytes());
                    }
                    pending.push_str(&text);
                    if pending.len() >= 2048 || last_flush.elapsed() >= Duration::from_millis(40) {
                        flush_output(&events, &run_id, &command_id, stream, &mut pending);
                        last_flush = Instant::now();
                    }
                }
                Err(_) => break,
            }
        }

        if !finished.load(Ordering::Relaxed) {
            flush_output(&events, &run_id, &command_id, stream, &mut pending);
        }
        remaining.fetch_sub(1, Ordering::Relaxed);
    });
}

fn configure_command(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

fn kill_process_tree(child: &mut Child) {
    #[cfg(windows)]
    {
        let pid = child.id();
        let mut tk = Command::new("taskkill");
        tk.args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        configure_command(&mut tk);
        if tk.status().map(|status| status.success()).unwrap_or(false) {
            return;
        }
        let _ = child.kill();
    }
    #[cfg(not(windows))]
    {
        let _ = child.kill();
    }
}

fn build_command(shell: &str, command: &str) -> Command {
    match shell {
        "powershell" => {
            let mut cmd = Command::new("powershell.exe");
            cmd.arg("-NoProfile")
                .arg("-NonInteractive")
                .arg("-Command")
                .arg(command);
            configure_command(&mut cmd);
            cmd
        }
        _ => {
            let mut cmd = Command::new("cmd.exe");
            cmd.arg("/D").arg("/S").arg("/C").arg(command);
            configure_command(&mut cmd);
            cmd
        }
    }
}

#[tauri::command]
pub fn execute_command(
    run_id: String,
    command_id: String,
    command: String,
    shell: String,
    cwd: Option<String>,
    on_event: Channel<CommandEvent>,
    registry: State<'_, ProcessRegistry>,
) -> Result<(), String> {
    let events: EventSender = Arc::new(Mutex::new(on_event));

    if shell != "powershell" && shell != "cmd" {
        return Err("unsupported shell".into());
    }

    let cwd = cwd.map(|value| value.trim().to_string()).filter(|v| !v.is_empty());
    if let Some(ref path) = cwd {
        let dir = PathBuf::from(path);
        if !dir.is_dir() {
            send_event(
                &events,
                CommandEvent::Finished {
                    run_id,
                    command_id,
                    success: false,
                    stopped: false,
                    exit_code: None,
                    stdout_tail: String::new(),
                    stderr_tail: String::new(),
                    error: Some(format!(
                        "working directory does not exist or is not absolute: {path}"
                    )),
                },
            );
            return Ok(());
        }
    }

    {
        let mut children = registry.children.lock().map_err(|e| e.to_string())?;
        if let Some(existing) = children.get_mut(&command_id) {
            kill_process_tree(existing);
        }
        children.remove(&command_id);
    }
    if let Ok(mut stopped) = registry.stopped.lock() {
        stopped.remove(&command_id);
    }

    let mut built = build_command(&shell, &command);
    built
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(path) = &cwd {
        built.current_dir(path);
    }
    let mut child = built.spawn().map_err(|e| e.to_string())?;
    let pid = child.id();
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    {
        let mut children = registry.children.lock().map_err(|e| e.to_string())?;
        children.insert(command_id.clone(), child);
    }

    send_event(
        &events,
        CommandEvent::Started {
            run_id: run_id.clone(),
            command_id: command_id.clone(),
            pid: Some(pid),
        },
    );

    let tails = Arc::new(Mutex::new(StreamTails::default()));
    let reader_count =
        usize::from(stdout_pipe.is_some()) + usize::from(stderr_pipe.is_some());
    let remaining_readers = Arc::new(AtomicUsize::new(reader_count));
    let readers_finished = Arc::new(AtomicBool::new(false));
    if let Some(pipe) = stdout_pipe {
        spawn_stream_reader(
            pipe,
            "stdout",
            run_id.clone(),
            command_id.clone(),
            events.clone(),
            tails.clone(),
            remaining_readers.clone(),
            readers_finished.clone(),
        );
    }
    if let Some(pipe) = stderr_pipe {
        spawn_stream_reader(
            pipe,
            "stderr",
            run_id.clone(),
            command_id.clone(),
            events.clone(),
            tails.clone(),
            remaining_readers.clone(),
            readers_finished.clone(),
        );
    }

    let children = registry.children.clone();
    let stopped_commands = registry.stopped.clone();
    let wait_command_id = command_id.clone();
    let wait_events = events.clone();
    let wait_tails = tails;
    let wait_readers = remaining_readers;
    let wait_finished = readers_finished;
    std::thread::spawn(move || {
        let final_status: Option<ExitStatus> = loop {
            let status = {
                let mut children = match children.lock() {
                    Ok(children) => children,
                    Err(_) => break None,
                };
                match children.get_mut(&wait_command_id) {
                    Some(child) if child.id() == pid => child.try_wait().ok().flatten(),
                    _ => break None,
                }
            };
            if let Some(status) = status {
                break Some(status);
            }
            std::thread::sleep(Duration::from_millis(40));
        };

        // 等輸出讀取執行緒把既有內容讀完，但不無限期等待：
        // 若管線被脫離的孫行程（例如 `code .`）佔住，時間到就直接收尾。
        let deadline = Instant::now() + READER_DRAIN_TIMEOUT;
        while wait_readers.load(Ordering::Relaxed) > 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        wait_finished.store(true, Ordering::Relaxed);

        if let Ok(mut children) = children.lock() {
            if children.get(&wait_command_id).map(|child| child.id()) == Some(pid) {
                children.remove(&wait_command_id);
            }
        }

        let (stdout_tail, stderr_tail) = match wait_tails.lock() {
            Ok(tails) => (tail(&tails.stdout), tail(&tails.stderr)),
            Err(_) => (String::new(), String::new()),
        };

        let was_stopped = stopped_commands
            .lock()
            .map(|mut set| set.remove(&wait_command_id))
            .unwrap_or(false);

        send_event(
            &wait_events,
            CommandEvent::Finished {
                run_id,
                command_id: wait_command_id,
                success: final_status.as_ref().map(|s| s.success()).unwrap_or(false),
                stopped: was_stopped || final_status.is_none(),
                exit_code: final_status.as_ref().and_then(|s| s.code()),
                stdout_tail,
                stderr_tail,
                error: None,
            },
        );
    });

    Ok(())
}

#[tauri::command]
pub fn stop_command(command_id: String, registry: State<'_, ProcessRegistry>) -> Result<bool, String> {
    let mut children = registry.children.lock().map_err(|e| e.to_string())?;
    let Some(child) = children.get_mut(&command_id) else {
        return Ok(false);
    };
    if let Ok(mut stopped) = registry.stopped.lock() {
        stopped.insert(command_id.clone());
    }
    kill_process_tree(child);
    Ok(true)
}

#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_event_fields_are_camel_case() {
        let event = CommandEvent::Finished {
            run_id: "run".into(),
            command_id: "cmd".into(),
            success: true,
            stopped: false,
            exit_code: Some(0),
            stdout_tail: String::new(),
            stderr_tail: String::new(),
            error: None,
        };
        let json = serde_json::to_value(&event).unwrap();
        assert_eq!(json["kind"], "finished");
        assert_eq!(json["runId"], "run");
        assert_eq!(json["commandId"], "cmd");
        assert_eq!(json["exitCode"], 0);
        assert_eq!(json["stdoutTail"], "");
    }
}



