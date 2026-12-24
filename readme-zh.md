# DevDef

繁體中文 | [English](README.md)

用一份 Markdown 維護個人開發規則，同步給 Codex、Claude Code 和 Pi。修改規則後，在各專案執行同步即可，不需重新安裝。

## 安裝

先安裝 [Node.js 22 或更新版本](https://nodejs.org/en/download)，其中已包含 npm。不需要安裝 Rust，也不需要下載 DevDef 原始碼。

在任意目錄執行：

```sh
npm install -g devdef
devdef --version
```

安裝後，即可從任意專案使用 `devdef`。支援 Windows、macOS、Linux 的 x64 和 ARM64。

如果找不到指令，請重新開啟終端，並確認 npm 的全域執行檔目錄已加入 PATH。

更新工具：

```sh
npm install -g devdef@latest
```

移除工具：

```sh
npm uninstall -g devdef
```

更新或移除工具都會保留個人規則庫。

## 開始使用

**1. 撰寫個人規則**

在任意目錄執行：

```sh
devdef edit
```

首次使用會引導你選擇規則庫位置，再用編輯器開啟該位置下的 `rules/default.md`，不是目前專案裡的檔案。選擇系統預設位置時，檔案路徑如下：

| 系統 | 預設規則檔 |
|---|---|
| Windows | `%APPDATA%\devdef\rules\default.md` |
| macOS | `~/Library/Application Support/devdef/rules/default.md` |
| Linux | `~/.config/devdef/rules/default.md`；若已設定 `XDG_CONFIG_HOME`，則為 `$XDG_CONFIG_HOME/devdef/rules/default.md` |

例如 Windows 通常是 `C:\Users\你的帳號\AppData\Roaming\devdef\rules\default.md`。不必手動尋找檔案，`devdef edit` 會直接開啟它。以自然語言撰寫規則，例如：

```markdown
- 使用繁體中文回答。
- 修改程式前，先閱讀專案既有規範。
- README 以使用者操作為主，保持簡潔。
```

**2. 設定目標專案**

到目標專案根目錄執行一次，勾選使用的 agents 與規則組：

```sh
devdef init
```

**3. 預覽並同步**

```sh
devdef sync --dry-run  # 預覽差異，不寫檔
devdef sync            # 套用變更
```

Codex 與 Pi 的規則寫入 `AGENTS.md`；Claude Code 的規則寫入 `CLAUDE.md`。DevDef 保留管理區塊外的手寫內容，沒有變更時不重寫檔案。

之後修改規則，只需在各專案再次執行 `devdef sync`，也可以從專案子目錄執行。已開啟的 agent 工作階段可能需要重新啟動，才會讀取新規則。

`devdef.toml` 和生成的指令檔可隨專案提交；個人規則庫獨立保存。

## 管理規則與儲存位置

```sh
devdef edit rust       # 建立或編輯另一組規則 rules/rust.md
devdef config          # 更改規則庫位置或恢復預設
devdef config --show   # 查看目前位置
```

想把規則放在自己的資料夾，例如 `D:\MyRules`：

1. 在任意目錄執行 `devdef config`。
2. 選擇 **Change library location**（更改規則庫位置），再選 **Choose a custom path**（自訂路徑）。
3. 輸入規則庫資料夾的完整路徑，例如 `D:\MyRules`；macOS／Linux 可輸入 `~/MyRules`。
4. 若原位置已有規則，選擇 **Transfer existing rules** 將規則複製到新位置並保留原檔，或選 **Use rules at the new location** 使用新位置的規則。同名檔案衝突時不會覆蓋。

設定會自動儲存。之後執行 `devdef edit` 就會開啟 `D:\MyRules\rules\default.md`，`devdef sync` 也會使用這裡的規則，不必每次指定路徑。若要恢復系統預設位置，在 `devdef config` 選擇 **Change library location**，再選 **Restore system default**。

一般使用只需透過 `devdef config` 設定。`DEVDEF_HOME` 是供腳本或臨時切換使用的環境變數，會覆寫上述設定。如果工具提示它已生效，請先在目前終端取消，再執行 `devdef config`：

```powershell
# PowerShell
Remove-Item Env:DEVDEF_HOME
devdef config
```

```sh
# Bash / Zsh
unset DEVDEF_HOME
devdef config
```

若曾在系統環境變數或 shell 啟動檔設定 `DEVDEF_HOME`，也需從該處移除，避免下次開啟終端時再次覆寫。

## 更換 agents 或規則組

每個專案的 `devdef.toml` 記錄「這個專案使用哪些 agents、套用哪些個人規則」。例如：

```toml
version = 1
agents = ["codex", "claude", "pi"]
rules = ["default", "rust"]
```

這份設定表示：從你的個人規則庫讀取 `rules/default.md`，再接上 `rules/rust.md` 的內容，寫入此專案的 `AGENTS.md` 和 `CLAUDE.md`。

想更換選擇時，修改這份設定，再於該專案執行 `devdef sync`。同步方向是「個人規則庫 → 目前專案」，不會把專案裡的修改寫回個人規則庫。其他專案也要各自執行同步才會更新。

規則名稱不含 `.md`，可使用英文字母、數字、`-` 或 `_`。移除 agent 後，下次同步會移除對應的管理區塊，保留手寫內容。

## 只為這個專案增加規則

直接編輯專案裡的指令檔：Codex／Pi 使用 `AGENTS.md`，Claude Code 使用 `CLAUDE.md`。把專案專用規則寫在 DevDef 的兩個標記外面，例如放在上方：

```markdown
# 此專案的規則

- 使用 PostgreSQL。
- 修改程式後執行 cargo test。

<!-- devdef:begin -->
這兩個標記之間是 DevDef 自動填入的個人規則。
<!-- devdef:end -->
```

上例中的專案規則只影響這個專案。之後執行 `devdef sync`，DevDef 只會更新兩個標記之間的內容，上方手寫的規則會保留。請勿直接修改標記之間的內容，因為下次同步會重新產生。

如果同時使用 Codex／Pi 和 Claude Code，請在 `AGENTS.md` 與 `CLAUDE.md` 各自加入專案規則；DevDef 不會替你同步這些手寫內容。

## 選擇編輯器

第一次執行 `devdef edit` 時，DevDef 會讓你選擇用什麼程式編輯規則：

- **System default application**：使用系統開啟 Markdown 檔案的預設程式。
- 選單列出的編輯器：DevDef 會從目前可用的指令中尋找已安裝的編輯器。
- **Specify another editor**：自行輸入編輯器的啟動指令名稱或執行檔完整路徑；下一步可填啟動參數，沒有則直接按 Enter。

例如使用 VS Code，可在選單選擇 `code`；若沒有列出，選 **Specify another editor**，輸入 `code`，參數填 `--wait`。執行檔路徑即使含空白，也不需要自行加引號；規則檔案路徑由 DevDef 自動帶入。

選擇會自動記住，之後執行 `devdef edit` 或 `devdef edit rust` 就會使用同一個編輯器，不必設定環境變數。

想換編輯器時：

1. 在任意目錄執行 `devdef config`。
2. 選擇 **Change editor**（更換編輯器）。
3. 選擇新的編輯器；下次執行 `devdef edit` 就會使用它。

`devdef config --show` 可以查看目前選擇。如果系統預設程式只能預覽 Markdown，或原本的編輯器已移除，請依上述步驟改選可編輯文字的程式。選單中的 **Cancel** 會取消這次選擇，保留原設定。
