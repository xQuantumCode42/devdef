# v0.1.0 驗證紀錄

## 已驗證（Windows x64）

- 隔離工具鏈 Rust 1.100.1，安裝於 myCode/.tooling/devdef-rust，未變更系統 PATH。
- 14 項自動測試：9 項單元測試與 5 項 CLI 整合測試。另包含舊設定相容、編輯器設定寫入與讀回、規則庫與編輯器設定保留、含空白路徑與引數傳遞、模擬外部編輯器啟動與失敗提示。
- 測試覆蓋：三個 agents 共用規則、中文與含空白路徑、CRLF、手寫前後內容保留、重跑無變更、子目錄尋找設定、dry-run 無寫入、缺少規則庫、非法規則名稱、來源保留標記、設定重複初始化、移除 adapter 區塊、標記損壞時所有輸出保持不變、規則轉移保留來源與衝突預檢。
- cargo fmt --check、cargo clippy --all-targets -- -D warnings、cargo build --release 通過。
- 真實終端操作 config 選單並選擇保留目前位置，正常結束且未寫入使用者設定。另操作新的 Change editor 選單，確認能偵測 code 與 notepad，取消選擇後保留原設定。

## 尚未驗證

- macOS/Linux 的原生編譯與執行。已加入 CI matrix，尚未執行遠端 workflow。
- 首次路徑引導、自訂位置儲存／重啟讀回與編輯器檔案關聯的完整人工流程。
- 真實 Codex、Claude Code、Pi 工作階段是否載入新增規則；自動測試僅驗證原生入口檔案的生成。
- 不同 Claude Code 版本與既有匯入的載入差異。現有匯入字串原樣保留，沒有解析或去重匯入內容。

## 行為界限

- 同步先完成全部輸入驗證，再逐檔原子替換。遇到寫入權限／磁碟錯誤仍可能只完成部分檔案；修正後可重跑，不提供跨檔交易。
- 規則轉移遇到檔名衝突會在開始前停止；執行期間 I/O 錯誤可能留下部分目的地副本，來源不會刪除，設定不會切換。
- 目前沒有安裝到使用者 PATH、建立 Git commit 或發布套件。

## 原生入口參考

- Codex：https://developers.openai.com/codex/guides/agents-md
- Claude Code：https://code.claude.com/docs/en/memory
- Pi：https://github.com/earendil-works/pi/tree/main/packages/coding-agent#context-files

依入口文件選擇 AGENTS.md／CLAUDE.md，不代表已完成真實 agent 驗收。既有覆寫、匯入與個別 agent 設定可能影響載入結果。

