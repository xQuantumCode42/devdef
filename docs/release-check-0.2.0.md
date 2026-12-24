# v0.2.0 發布前檢查

結論：本機可檢查的設定與 Windows x64 安裝包已通過；完整跨平台發布包尚未準備完成，現在不應直接發布。

## 已確認

- README.md 為英文、readme-zh.md 為繁體中文，皆改為正式 `npm install -g devdef`，保留更新、移除與 PATH 提示；移除預覽包及尚未發布的段落。
- Cargo.toml、Cargo.lock、package.json 的版本一致為 0.2.0。
- npm 名稱為 devdef，指令入口為 npm/bin/devdef.cjs，最低 Node.js 版本為 22。
- publishConfig 指定官方 npm registry、public 存取與 latest 標籤。根套件未設 private；本機預覽包設為 private 並限定 Windows x64，避免誤發布。
- npm 安裝沒有 runtime 相依套件或安裝腳本，不需要 Rust。
- 六個平台的 manifest 與 GitHub Actions target/檔名相符；workflow 僅有 contents: read 權限，沒有 npm publish 步驟。
- 打包前檢查必要 README、啟動器及平台表、Cargo.lock 版本、一般非空執行檔與 LF shebang；Unix 平台另檢查執行權限。
- pack:release 會在 Linux/macOS 恢復執行權限後打包；完整跨平台套件禁止從 Windows 打包，以免遺失 Unix 執行權限。
- 已重新打包 Windows x64 預覽檔，核對壓縮檔僅含 6 個預期檔案，README 與原始檔一致，沒有個人規則、設定、測試或建置來源。
- 最新預覽包已在隔離 prefix 離線 npm 全域安裝，從其他目錄執行 --version 和 --help 成功。

## 本次驗證

- Rust：14 項測試通過；cargo fmt --check 與 Clippy 通過。
- npm：2 項測試通過，1 項 POSIX 專用測試在 Windows 跳過。
- workflow YAML 解析、六平台對照與發布權限檢查通過；尚未執行遠端 workflow。
- pack:release 如預期拒絕打包：缺少 win32-arm64，其他四個非 Windows x64 目標也尚不存在。

## 發布前仍需完成

1. 提交並推送本次修改，於 GitHub 執行 Build npm package。
2. 六平台建置及安裝測試全部成功後，取得完整 devdef-npm artifact；目前只有 Windows x64，不能使用本機預覽包發布。
3. 確認 npm 帳號、2FA，以及 devdef 名稱的發布權限；尚未檢查登入狀態，也未保留名稱。
4. 尚未指定 license 或加入授權檔，未自行選擇授權。這不是 npm 技術上的發布阻擋條件，但應由專案擁有者決定。
5. 對完整 release tarball 執行發布 dry-run；目前沒有完整 tarball，所以未把預覽包的結果當成正式發布驗收。

README 已依要求預先改成正式發布文案，不代表套件已能從 registry 安裝。本次沒有提交、推送、建立 tag、登入 npm、觸發遠端建置或實際發布。
