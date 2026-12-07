<p align="center">
  <img src="app-icon.png" alt="copy-pocket logo" width="96" />
</p>

# copy-pocket

本機端的常用指令收納工具，以 React + Tauri 2 建立。可依分類與群組整理指令、快速搜尋與複製，支援在桌面版直接執行指令與查看輸出，並提供迷你懸浮模式、視窗置頂、透明度、主題、語系與字級設定。資料只存放在本機，不會上傳。  
A local command snippet organizer built with React + Tauri 2. Organize commands by category and group, search and copy quickly, run commands and inspect output in the desktop app, and use a mini floating mode with window pinning, opacity, theme, language, and font size settings. All data stays local.

---

## 使用說明 / User Guide

### 1. 介面與排版 / Interface & Layout

- **主畫面：** 上方為分類區與分類搜尋，下方為指令搜尋與指令清單；底部狀態列顯示分類數、群組數與目前篩選結果。
- **分類收合：** 分類區可收合，收合後改以下拉選單切換分類。
- **輸出面板：** 開啟終端機/輸出面板時，會在主畫面右側顯示執行結果，可拖曳分隔線調整寬度。

- **Main view:** Categories and category search on top, command search and command list below; the status bar shows category/group counts and filtered results.
- **Collapsible categories:** The category area can collapse into a dropdown.
- **Output panel:** When opened, execution output appears on the right side and its width can be resized by dragging the divider.

### 2. 視窗操作 / Window Controls

- 標題列左側為設定選單、透明度滑桿、視窗置頂；右側為縮小、迷你模式、關閉。
- 視窗無原生邊框，可拖曳標題列空白處移動視窗；一般模式可拖曳視窗邊緣調整大小。
- **透明度：** `40%–100%`，預設 `100%`；迷你模式展開面板共用同一設定。
- **置頂：** 可切換視窗是否永遠顯示在最上層。
- 視窗控制僅在 Tauri 桌面版生效；瀏覽器 `npm run dev` 中無法控制原生視窗行為。

- The title bar includes settings, opacity slider, and always-on-top on the left; minimize, mini mode, and close on the right.
- The native frame is hidden; drag the title bar to move the window, and drag edges to resize in normal mode.
- **Opacity:** `40%–100%` (default `100%`), shared with the expanded mini panel.
- **Always on top:** Keeps the window above others.
- Window controls work in the Tauri desktop app; native window actions are unavailable in browser dev mode.

### 3. 分類 / Categories

- 可新增、重新命名、拖曳排序、鎖定/解鎖與刪除分類。
- 已鎖定分類不可刪除；刪除分類會一併刪除其中的群組與指令，且無法復原。
- 可用分類搜尋框過濾頁籤，點擊頁籤切換目前分類。

- Create, rename, drag-reorder, lock/unlock, and delete categories.
- Locked categories cannot be deleted. Deleting a category also removes its groups and commands permanently.
- Filter tabs with category search and click a tab to switch.

### 4. 指令與群組 / Commands & Groups

- 可在目前分類新增指令；標題可留空，建議填寫說明與指令內容。
- 可新增群組，並在群組標題列直接新增該群組的指令。
- 指令可拖曳到群組或「未分組」；群組可拖曳調整順序，亦可收合/展開。
- 刪除群組時，群組內指令會移回「未分組」，不會被刪除。
- 可隱藏指令標題讓畫面更精簡（滑過或聚焦時仍可顯示）。

- Add commands to the current category; title is optional, but notes/content are recommended.
- Create groups and add commands directly inside a group.
- Drag commands between groups/Ungrouped; drag groups to reorder and collapse/expand them.
- Deleting a group moves its commands back to **Ungrouped**.
- Command titles can be hidden for a cleaner view (still shown on hover/focus).

### 5. 執行與輸出 / Run & Output

- 每個指令可設定執行模式：跟隨群組、自訂執行、或僅複製不執行。
- 群組/指令可設定預設工作目錄與 Shell（PowerShell / CMD）。
- 在桌面版可執行指令、停止執行中的程序，並在輸出面板查看 stdout/stderr、結束碼、工作目錄與 Shell。
- 可複製輸出內容；瀏覽器預覽模式不支援實際執行（仍可複製指令）。

- Each command can run by group defaults, custom settings, or copy-only mode.
- Groups/commands can define default working directory and shell (PowerShell / CMD).
- In the desktop app, run/stop commands and inspect stdout/stderr, exit code, working directory, and shell in the output panel.
- Output can be copied; browser preview mode cannot execute commands (copy still works).

### 6. 搜尋、複製與快捷鍵 / Search, Copy & Shortcuts

- 指令搜尋會比對目前分類中的標題、說明與指令內容。
- `Ctrl + K`（macOS：`⌘ + K`）聚焦指令搜尋框。
- `Esc` 關閉選單/表單/對話框；若焦點在搜尋框則清空搜尋。
- 點擊指令內容或複製按鈕即可複製，成功會顯示綠色勾勾與提示。
- 長指令可用水平捲軸檢視，亦支援 `Shift + 左鍵拖曳` 或中鍵拖曳平移。

- Search matches title, notes, and command content in the current category.
- `Ctrl + K` (`⌘ + K` on macOS) focuses command search.
- `Esc` closes menus/forms/dialogs, or clears search when focused.
- Click a command or copy button to copy; success shows a checkmark and toast.
- For long commands, use the horizontal scrollbar or pan with `Shift + Left-drag` / middle-drag.

### 7. 迷你懸浮模式 / Mini Floating Mode

- 可切換成膠囊式迷你視窗，停留在目前位置，不會跳到角落。
- 可拖曳膠囊移動視窗、從下拉選單切換分類、懸停展開指令面板並點擊複製。
- 迷你面板可調整寬度與高度；展開面板中的按鈕可置頂、釘選面板、開啟輸出、回到完整視窗、縮小或關閉。
- 迷你模式會跟隨主題、語系、字級與透明度設定。

- Switch to a compact floating capsule that stays in place.
- Drag to move, switch category via dropdown, hover to expand commands, and click to copy.
- The mini panel supports width/height resizing; controls include pin, panel pin, output toggle, restore, minimize, and close.
- Mini mode follows theme, language, font size, and opacity settings.

### 8. 外觀設定 / Appearance Settings

- 設定選單可調整主題（深色/淺色）、語系（繁中/English）與字級（小/中/大）。
- 透明度由標題列滑桿控制；新增/編輯表單以置中彈窗顯示。

- Settings menu controls theme (Dark/Light), language (繁中/English), and font size (S/M/L).
- Opacity is controlled from the title bar; add/edit forms use centered modals.

### 9. 資料存放 / Data Storage

- 分類、群組、指令與偏好設定都存放在本機 WebView 的 `localStorage`，不需登入或連網。
- 清除應用程式/WebView 資料或移除 App 會清除這些資料；目前沒有內建匯出/匯入功能。

- Categories, groups, commands, and preferences are stored locally in the WebView `localStorage`.
- Clearing app/WebView data or uninstalling removes saved data. No built-in export/import yet.

---

## 開發 / Development

```bash
npm install          # 安裝依賴 / Install dependencies
npm run dev          # 啟動前端開發伺服器 / Start Vite dev server (http://localhost:1420)
npm run build        # TypeScript 檢查 + 前端打包 / Type check + build frontend
npm run tauri dev    # 啟動 Tauri 桌面開發模式 / Run desktop app in dev mode
npm run tauri build  # 建置桌面安裝檔/執行檔 / Build desktop installer/executable
```

- **環境需求 / Prerequisites:** 建置桌面版需要 [Rust 工具鏈](https://rust-lang.org)。
- **Windows 執行環境 / Windows Runtime:** 需要 WebView2 Runtime；若執行檔同層有 `WebView2Runtime` 資料夾，程式會優先使用。

- **Prerequisites:** [Rust toolchain](https://rust-lang.org) is required for desktop builds.
- **Windows runtime:** WebView2 Runtime is required; a local `WebView2Runtime` folder next to the executable is used first when present.

---

## 授權與使用條款 / License & Usage Terms

Copyright (c) 2026 larry369.

本專案採用 **MIT + Commons Clause** 授權（詳見 [LICENSE](LICENSE)）。歡迎免費下載、修改，或於**個人及公司內部使用**；但未經作者書面同意，嚴禁直接販售本工具，或將其作為付費產品、商業服務向第三方收費。

This project is licensed under the **MIT License with Commons Clause** (see [LICENSE](LICENSE)). Free to use, modify, and deploy for **personal or internal company use**. Selling it or offering it as a paid product/service to third parties is prohibited without prior written permission.
