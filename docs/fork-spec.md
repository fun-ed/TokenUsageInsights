# Fork 規格（Canonical Spec）

本文件是 `fun-ed/TokenUsageInsights` 的正式產品與維運規格。README、`AGENTS.md`、專案 skill 與 Serena memory 都以本文件為準。upstream `doggy8088/TokenUsageInsights` 只是可選擇性移植的程式來源，不是規格來源；兩者衝突時一律以本文件為準。

## 1. 產品範圍

- 本機優先：只讀取本機 AI 助理資料，匯入 `~/.token-usage-insights/token_usage_insights.db`（可用 `INSIGHTS_DIR` 覆寫）。不上傳使用紀錄。
- 支援來源：Antigravity、Copilot（CLI、App、VS Code）、Codex、Claude Code、Cursor、Grok Build、Pi、OMP、Muse Code、MiniMax Code、Devin CLI。
- 支援平台：**只有 macOS 與 Linux**。Windows 不在支援範圍。
- 發行：只有手動發行。沒有 CI/CD。

## 2. Fork 專屬功能（必須保留）

### 2.1 Claude Code 多 profile

- 來源：預設根目錄 `~/.claude`（或 `CLAUDE_DIR`），加上 `~/.claude-profiles/<name>/`，且該目錄底下要有 `projects/`。
- 每次 sync 都重新掃描 `~/.claude-profiles/*`。新增 profile 不需要改設定；沒有 `projects/` 的 profile（例如空的 `personal`）會略過，直到出現資料。
- 設定 `CLAUDE_DIR` 時只讀該目錄，不掃描 profiles。背景服務不可設定 `CLAUDE_DIR`，否則 profile 會停止匯入。
- 來源識別：`source_kind` 為 `claude-default` 或 `claude-profile:<name>`；每個 profile 保留獨立的 `source_dir_key` 與路徑安全的 transcript 查找。
- Web UI：session 列表與模型明細以 badge 顯示來源，`Default` 或 profile 名稱（`work`、`p2`、`personal`）。
- 實作位置：`src/db.rs` `get_claude_sources()`、`static/app.js` `getSessionSourceBadge()`。

### 2.2 OMP 多 profile

- 預設來源 root 為 `~/.omp`，讀取 `agent/sessions`（`~/.omp/agent/sessions`）；profile source root 為 `~/.omp/profiles/<name>`，讀取其 `agent/sessions`。每次 sync 都重新發現 profiles，新 profile 不需手動設定。
- 明確設定 `OMP_DIR` 時只讀該 OMP root，並停用 profile 自動發現。
- 來源識別：預設來源保留相容性 `source_kind='omp-session'`，profile 使用 `source_kind='omp-profile:<name>'`。每筆 session 保留 `assistant_type`、`source_kind`、`source_dir_key` 的完整資料庫 identity；報表分組、費用、匯出與 Session 詳情查找皆須保留此 identity，詳情路徑必須限制在該來源 root 內。
- Token 用量與每回合 `usage.cost` 來源為 session JSONL；不得從 binary blobs 或 SQLite 擷取 OMP 用量。
- OMP 設定教學與總覽都列出預設來源及 profile 的偵測狀態與 config/sessions 路徑。

### 2.3 總覽（all harness）

- 側欄 **總覽** 使用 pseudo-assistant `all`，合併所有助理與 profile 的日、月、年報表。唯讀：不提供匯入、匯出、匯入紀錄、回滾與 Session 詳情；手動同步會同步所有來源。
- 總覽模式要保留每個 session 的助理與 profile badge，並依總 token 顯示 Harness 排名。
- 排名表同時顯示各 Agent 的 Token、費用與佔比，點選可切換到該 Agent 的同期報表。月度與年度另有依 Agent 堆疊的長條圖（Token／費用切換，預設 Token）。
- 此設計以 upstream `4a5c3da`「全部 Agent」為基礎合併，名稱、圖示與排名規則以本節為準。
- 設定教學在總覽顯示所有資料來源與偵測狀態，Claude Code 與 OMP 都列出預設來源及每個 profile 的名稱和路徑。

### 2.4 自動匯入

- 自動匯入要靠 server 常駐。server 啟動與執行期間會 sync 所有來源。
- macOS：`scripts/install.sh --service` 安裝 launchd agent `com.tokenusageinsights`（`RunAtLoad`、`KeepAlive`）。Linux：systemd user service。
- `HOST` 預設 `0.0.0.0`（區網可連）；只限本機時用 `HOST=127.0.0.1`。
- 不可在安裝目錄內直接執行 `install.sh`。它會先刪除 `static/`、`shell/`、`scripts/` 再複製；來源與目的相同時會刪掉資源。請從解壓縮的 release 或暫存副本執行。

### 2.5 資料保留

- 本程式只能匯入仍存在的 transcript。Claude Code 預設 `cleanupPeriodDays` 為 30 天，超過就刪除 transcript；`history.jsonl` 只有 prompt，沒有 token 用量，無法補算。
- 每個 Claude 根目錄（`~/.claude` 與每個 profile）的 `settings.json` 都應設定 `"cleanupPeriodDays": 365` 或更長。
- 已知缺口：2026-01 至 2026-07 的 Claude transcript 已被清除，DB 沒有這段資料。

### 2.6 額外資料來源（`additional_sources`）

- `config.yaml` 的 `additional_sources.<tool>` 可為任一工具追加多個根目錄（upstream `223d998`）。設定檔搜尋順序：`INSIGHTS_DIR`（或預設 insights 目錄）、`~/.token-usage-insights/`、工作目錄；只用第一個存在的檔案。每次 sync 都重新載入。
- 額外目錄只追加，不取代預設來源、Claude profile 或 OMP profile；與既有來源相同的目錄（含 symlink）只掃描一次。
- Claude Code 與 OMP 的額外目錄是獨立來源：`source_kind` 為 `claude-source:<hex>` 或 `omp-source:<hex>`（hex 為正規化絕對路徑的位元組），OMP 另保留同值 `source_dir_key`。Web UI badge 顯示路徑末兩段。
- 其他工具共用主要來源的 `source_kind`，以 `<tool>:source:<hex>:` 前綴區隔同步游標；主要來源保留舊游標。
- 路徑只展開 `~`、`$HOME`；不得加入 Windows 路徑展開或文件。

### 2.7 Claude 模型與 Fast Mode 計價

- v10.0.18 對齊 upstream v1.2.1 的非 Windows 變更。Claude Code 以 assistant event 的 `message.usage.speed` 辨識速度；值去除空白後不分大小寫為 `fast` 時，`model` 與 `model_id` 加上 `-fast` 後綴，已含後綴則不重複追加。`standard` 或缺值不改模型名稱，不從目前設定猜測歷史速度。
- 隨附牌價新增 Global／Cursor 的 Opus 5.5 Fast 與 Sonnet 5.5，Sonnet 5 修正為輸入／快取讀取／輸出每百萬 Token US$2／0.20／10。Opus 5.5 為 US$4／0.20／20，Fast 為 US$8／0.40／40；移除舊 Opus 5.5 的 200K 分段條目，對齊上游標準牌價。這些是估算規則，不代表實際帳單。
- 保留 fork 的 models.dev 價格快取、provider 識別與較具體模型優先比對。簡短名稱不得誤配到較長的 Fast 模型；原有其他模型的上下文分段維持不變。
- Claude parser 遷移標記升至 `migration:claude_code_subagents_v3`，一次重置預設、profile 與額外來源的逐字稿游標，重新解析仍存在的檔案。來源隔離與交易替換維持不變；失去逐字稿的歷史資料保留，無法補判其速度。重複同步不重複計算 Token。
- 詳情時間軸使用同一個速度後綴轉換，Fast Mode 的模型與 thinking effort 必須保持配對。遷移時由舊子代理儲存的 `agent-*.jsonl` 檔名還原獨立會話 ID 與父 ID，並以逐字稿識別隔離舊列，包含已消失的逐字稿；重新解析父會話不得刪除這些歷史子代理用量。

### 2.8 背景同步與 Antigravity 原生來源（upstream v1.3.2）

- v10.0.19 選擇性移植 upstream v1.2.1 → v1.3.2 的非 Windows 變更（`457d8d0`、`42fd4f3`、`5037a1f`、`e9fd923`、`82b83c8`、`9a72368`、`547f8c7`）。
- 背景同步最新檔案優先、可協作中斷，`/api/version` 回報 `syncing`、`initial_sync_completed`、`data_revision`，看板在啟動同步期間據此自動刷新。Claude 同步保留 `source_kind` 同步鍵與 mtime 變更判斷；OMP profile／額外來源保留各自 `state_prefix`。
- Antigravity 直接讀取 `brain/<session-id>/.system_generated/logs/transcript_full.jsonl`，唯讀查詢 `conversations/<session-id>.db` 的模型與 workspace URI；舊 `usage/` hook 記錄仍匯入，同會話以原生資料取代、不重複計費。workspace URI 只接受本機 `file://` 路徑，不處理 Windows 磁碟代號或 UNC。
- 未移植 `7d9a170`（建置日期取代側欄日期）：fork 自 v10.0.7 起側欄顯示瀏覽器本地日期，兩者衝突時保留 fork 行為。

### 2.9 會話標題顯示

- v10.0.20 起，會話列表、圖表標籤、詳情標題與模型會話清單隱藏 `<pasted_content ...>` 開頭及結尾標記，保留其中的文字；缺少結尾標記時仍清除完整的開頭標記。
- 標題以 `<system-reminder>` 開頭，且工作路徑不分大小寫含 `magpie` 時，顯示為 `Magpie`。其他標題不套用此標記。
- 僅調整 UI 顯示，不修改原始逐字稿、資料庫標題、Harness 分類或 Token 統計，也不進行跨 Harness 去重。

### 2.10 Copilot CLI 逐筆用量修補（upstream v1.4.1）

- v10.0.22 選擇性移植 upstream `v1.3.2...v1.4.1` 的 `dcad888`、`2797e2a` 與 `8b8639a`，不採用 upstream 版本號、發行設定或 Windows 專用內容。
- Copilot CLI 合併 `session-state/<session-id>/events.jsonl` 的 `session.usage_record` 與 `session-store.db` 逐筆用量。一對一配對去重後，保留穩定呼叫識別碼及實際 UTC 時間，不再以最早時間代表整天或整個 session；累計快照不另外計入。來源間耗時欄位的細微差異不作為不同呼叫的依據。
- `migration:copilot_cli_per_call_usage_v4:<source-key>` 依正規化根目錄觸發歷史修補，忽略舊游標。每個 session 獨立交易替換；未完成、無效或無法唯一配對的事件，以及不足以覆蓋既有用量的來源，保留原資料並以 pending 標記重試。SQLite 來源暫時缺席且無法保留既有呼叫或已知 effort 時，同樣延後替換，待來源恢復後重試。手動匯入、Copilot App 與其他來源不受替換影響，原始來源維持唯讀。
- 保留 fork 的 thinking effort：SQLite 原生呼叫的 effort 隨一對一配對保存；只有事件檔且無已知 effort 的呼叫維持空值，不從目前設定推測歷史。來源識別、子代理歸屬與快取 Token 計算規則維持不變。
- 牌價新增 Ollama `muse-spark-open`，支援 `muse-spark-open:cloud`；每百萬 Token 的輸入／快取讀取／輸出為 US$1.25／0.15／4.25，未公布的 Batch 費率為 `N/A`。來源為 [Ollama 模型頁](https://ollama.com/library/muse-spark-open)，保留 fork 的其他牌價與 models.dev 比對規則。

### 2.11 每日模型佔比（upstream v1.5.0）

- v10.0.23 選擇性移植 upstream `e81697a`。每日報表沿用月／年度的模型彙總與 Session 展開，顯示模型排名、會話數、Token 與估算費用，支援單一 Agent 與總覽。
- `/api/:assistant/usage/:date` 新增 `models`，模型 Session 查詢支援 `YYYY-MM-DD`，並保留既有年／月查詢。重用 `reporting::summarize_models_by_mode` 與來源隔離，不改變計價、thinking effort 或 transcript 安全邊界，彙總維持在 `spawn_blocking` 執行。
- 不變更資料庫結構、環境變數或安裝方式。未移植 upstream `f13ef39` 的 CI/CD 與四平台發行流程，也不採用 upstream 版本號。

### 2.12 GPT-6.1 Terra 定價（upstream v1.5.1）

- v10.0.24 選擇性移植 upstream `8abd751` 的四筆定價。Global 的輸入加快取讀取不超過 272K 時，每百萬 Token 輸入／快取讀取／輸出為 US$1.00／0.05／5.00；超過時為 US$2.00／0.10／7.50。Cursor 使用 US$1.00／0.05／5.00。
- 價格表保留 Batch 短上下文 US$0.50／0.025／2.50 與長上下文 US$1.00／0.05／3.75；報表仍使用既有標準費率與 models.dev 優先規則。費用為估算，不代表實際帳單。
- 不變更資料庫、API、CLI 或環境變數，不採用 upstream 版本與發行設定。

### 2.13 選用外部用量來源（v10.0.25）

- 選用整合預設關閉，僅限 loopback 瀏覽器明確啟用後讀取；離開整合頁或停用時會取消未完成請求。所有來源維持唯讀，不匯入 SQLite、不寫入原始檔、不與既有報表或彼此合計。
- Magpie `usage.jsonl` 依 `event.agent` 與 GMT+8 日期顯示 Token、模型與 API 等效 USD。未知模型、cache write、缺少 Token 或未定價事件必須顯示為未定價，不能假設為 US$0。
- CodeBurn 只接受 `$CODEBURN_CACHE_DIR/daily-cache.v74.json`（預設 `~/.cache/codeburn/daily-cache.v74.json`）。v74 是本 release 支援的 schema；不依檔名排序、mtime 或資料量猜測其他保留 cache 是否 active。只讀 daily aggregate、模型、Token、calls、來源估計 USD 與 cache metadata；不讀 projects、session、帳戶或憑證。`tzKey`、完整／watermark 與最後計算日是 cache 宣告，不等同即時資料或帳單。
- ccusage 不自動執行、不安裝、不使用 `npx` 或快取的可執行檔。使用者可選擇 `ccusage daily --json --breakdown` 的 JSON，僅在當前頁面解析現行 `daily[].modelBreakdowns[]` 或舊版 `type=daily/data`。拒絕專案／session 資料、重複日期與無效欄位；`missingPricing` 的日期與模型 USD 一律未知。上傳報告未宣告時區時不得推論其日期時區。

### 2.14 選擇性同步 upstream v1.6.2（v10.0.26）

- 同步範圍為 upstream `v1.5.1...v1.6.2`。保留 fork 版本 `10.x.y`，不直接 merge，不引入 Windows、CI/CD、PR 管理技能或 upstream 發行設定。
- 週／自訂區間報表接受含起訖日、最長 366 天的區間。新增 `/api/:assistant/range/:start/:end`，模型 Session 查詢支援 `start~end`；維持總覽、Claude／OMP 多來源、thinking effort 與估算計價規則。日／月／年與區間切換時，遲到的回應不得覆蓋目前看板。
- Antigravity 原生來源支援巢狀子代理、名稱與角色，以及跨代理訊息時間軸。同步指紋包含子代理描述檔；解析器更新後重新解析仍存在的原生會話，不清除資料庫。
- CLI `export-all --out` 可明確指定 Azure Blob HTTPS SAS URL；`import --url` 可明確下載 HTTPS JSON。這是使用者主動要求的網路操作，預設仍使用本機資料；不新增背景上傳，不在成功或錯誤訊息回顯 SAS 簽章。
- 選用 `docker/tui-docker.sh` 以名稱隔離容器與資料磁碟區，預設只公開 loopback 埠號。容器不掛載使用者的 AI 工具目錄，資料來自明確匯入，不自動更新執行檔。
- 隨附牌價依 upstream `bb56169` 修正 GPT-5.6 Sol／Terra／Luna、Daybreak／Reserve 別名、GPT-5.4-mini 與 Gemini 3 Flash Preview；保留 models.dev 優先規則。`scripts/pricing-check.mjs` 只在手動執行時讀取官方定價並輸出報告，不自動修改 CSV、建立 issue 或安裝排程。

### 2.15 選擇性同步 upstream v1.6.5（v10.0.27）

- 同步 upstream `v1.6.2...v1.6.5` 的 `dac0cb4`、`45592af` 與 `12c0133`，僅移植定價及報表警告修正。
- MiMo-V2.6-Pro 每百萬 Token 輸入／快取讀取／輸出為 US$0.435／0.0036／0.87；Flash 為 US$0.14／0.0028／0.28。Kimi K3.1 Pro 為 US$2／0.20／10，支援顯示名稱與 `:cloud` 別名。保留 models.dev 優先規則，費用仍為估算。
- `copilot-search-a`、`copilot-search-b` 與 `Unknown Model` 缺少定價時略過警告，保留 Token 統計與原有費用處理；其他缺少定價的模型仍提示一次。不變更資料庫、API 或環境變數，不引入 upstream CI/CD 或版本設定。

### 2.16 Devin CLI 本機來源與定價（v10.0.28）

- 預設唯讀 `~/.local/share/devin/cli/sessions.db`；使用 `XDG_DATA_HOME` 時，資料庫位於該目錄下的 `devin/cli/sessions.db`。`DEVIN_DIR` 可覆寫來源 root。只讀取 `sessions` 與 `message_nodes`，不修改 Devin 資料庫。
- 只採用本機逐次呼叫用量，模型與 effort 取自每次呼叫的 metadata。以 Devin 來源 identity 隔離資料，依 request/message 去重；不呼叫雲端 API，也不把 ATIF 記錄重複計入。
- 模型名稱中的 Fast、Lightning、Priority 速度後綴必須保留；effort 後綴則正規化供既有報表與定價使用。不得依來源回報的 USD 或 ACU 推算費用；未知模型維持未定價。
- `devin models list --format json` 公布的每百萬 Token 輸入／快取讀取／輸出費率：SWE 1.6 與 1.7 為 US$0.50／0.20／2.50；SWE 2 Lightning 為 US$1／0.10／5；Muse Wonder 1.0 為 US$4／0.20／20。SWE 2 與 SWE 2 Flash 僅列為 Free tier，未公布數值 USD 費率，不建立推測價格列。
- Claude Fable 5.2 依 [Anthropic 官方定價](https://platform.claude.com/docs/en/about-claude/pricing) 使用每百萬 Token 輸入／快取讀取／輸出標準 US$8／0.20／40、Fast US$16／0.40／80、Batch US$4／0.10／20；依既有模型比對與快取寫入規則計價。
- 不新增 SQLite schema migration 或直接相依；新增 Devin 助理類型、來源設定與設定 API 欄位。更新現有版本範圍內的 Rust 相依鎖定版本。

### 2.17 Devin 空用量失敗呼叫（v10.0.29）

- 失敗呼叫可能具有 metrics 物件，但 `input_tokens` 為 `null`，其餘 Token 為零、`null` 或缺值。所有 Token 都沒有用量時略過該呼叫，不阻擋同一來源的正常紀錄；非空的無效數值仍視為損毀資料。


### 2.18 選擇性同步 upstream v1.7.0（v10.0.31）

- 同步範圍為 `v1.6.5...v1.7.0` 的 `b253ae9`、`e45b4a1`、`738e827`、`ac3102d`。保留 fork 的版本、下載來源及平台範圍。
- Copilot App 以既有註冊來源隔離事件檔、`session-store.db` 與 `data.db.sessions`，逐筆對帳並保留父子歸屬及推理強度。已匯入但來源不完整的資料保留並待重試。SQLite 使用正規化的父層身分區隔同名會話，批次匯入依回合覆蓋判斷衝突並記錄 `skipped_conflicts`。
- Antigravity 同步正規化官方模型別名，更新內建牌價與手動定價檢查的模型清單。保留 fork 的 models.dev 比對及既有 Fable 5.2 Fast 定價。

### 2.19 選擇性同步 upstream v1.8.1（v10.0.32）

- 同步範圍為 `v1.7.0...v1.8.1`。移植可搜尋的會話對話檢視、舊回覆呈現相容性、Claude 快照去重、期間切換按鈕與助理名稱標籤。會話詳情繼續從各來源的本機逐字稿讀取。
- `b591292` 新增 Gemini 4 Neon 與 Low、Medium、High、Extra 隨附定價。每百萬 Token 輸入／快取讀取／輸出標準費率為 US$3／0.15／15，Batch 費率為 US$1.50／0.075／7.50。
- `b64eff85` 修正的兩張 Codex 文件截圖未收錄於 fork，沿用現有的看板截圖。

### 2.20 選擇性同步 upstream v1.8.2（v10.0.33）

- 同步範圍為 `v1.8.1...v1.8.2`。隨附定價新增 GPT-6.2 Sol／Astra 的標準、長上下文、Batch 與 Cursor 費率。
- Antigravity CLI 辨識 `gemini-pro-orchestrator-neon` 並以 Orchestrator (Neon) 計價。既有 SQLite 紀錄透過版本化遷移重新正規化模型名稱。手動定價檢查同時支援新舊 Planner 表格。
- 定價檢查維持手動產生報告。日期驗證與自動更新的布林判斷已有等效實作。

### 2.21 選擇性同步 upstream v1.10.0（v10.0.34）

- 同步範圍為 `v1.8.2...v1.10.0`。`071909ae` 新增跨歷史搜尋，可依助理、日期與內容類型篩選，從結果開啟對應的會話訊息。搜尋保留 Claude、OMP 等多來源識別，並支援 Devin CLI。更多選單保留 fork 的選用整合入口。
- `/api/:assistant/search` 僅接受本機連線。搜尋索引存放於 `INSIGHTS_DIR/search-index/transcripts.db`，所在目錄限擁有者存取。索引包含對話與工具內容片段，獨立於用量資料庫。背景及手動同步會更新索引，逐字稿不存在時清除對應索引並保留用量。
- `ab1c6e35` 將 Antigravity CLI 與桌面 App 合併到同一個 Agent，各自保留來源、游標及會話路徑。App 預設讀取 `~/.gemini/antigravity`，可用 `ANTIGRAVITY_APP_DIR` 覆寫，或在 `additional_sources.antigravity_app` 追加來源。曾以 CLI 類型匯入的同根目錄 App 用量會遷移至 App 來源，包含已失去原始逐字稿的歷史紀錄。
- OMP 採用 models.dev v1 `cost.tiers`。以每筆輸入與快取讀取 Token 的總和判斷門檻，套用已超過的最高級距。

### 2.22 VS Code Agent Host（v10.0.35）

- 看板以 `vscode` 顯示獨立的 VS Code Agent 用量。從 VS Code Stable、Insiders 與既有 VS Code 自訂資料根目錄唯讀查詢 `User/globalStorage/agent-host.db`。只依目前 catalog 中本機 `copilotcli` 會話的 `sdkSessionId` 重新歸屬對應的 Copilot SDK 用量與子代理，沿用原本的逐筆用量和逐字稿，不另計 Agent Host 的用量快照。
- Agent Host 目錄中的外部會話、其他 provider 與現有 Copilot 擴充套件 `chatSessions` 維持各自收集規則。缺少 catalog 時保留已確認的來源歸屬。其他 Agent Host provider 需要各自可驗證的會話識別與本機用量來源。

### 2.23 選擇性同步 upstream v1.11.0（v10.0.36）

- 同步 `v1.10.0...v1.11.0` 的來源診斷、資料重置、自訂定價與 CLI 說明。啟動時列出實際載入的 `additional_sources`，標示缺少或重複的根目錄。
- `sources` 與 `reset` 只提供本機 CLI。試跑使用唯讀資料庫。`reset` 預設只清同步游標，保留用量、匯入、hook 游標與遷移標記。刪除模式需要 `--yes`，刪除與游標重置在同一個交易內執行。
- `rows` 刪除選定範圍的收集用量，保留匯入列及批次，可用 `--source-dir` 限定單一根目錄。`all` 同時刪除選定 Agent 的匯入資料。看板與重置共用資料目錄鎖。Copilot 與 VS Code Agent Host 的 SDK 游標可一併重新掃描，刪除用量仍按 Agent 與來源限定。
- `pricing.models` 接受每百萬 Token 的 USD 費率或既有模型別名。自訂規則優先於預設估算規則。OMP 原生會話仍先估算，無法估算時才採用來源費用，其餘來源沿用原有費用優先順序。每次載入費率時重讀設定檔，歷史用量依更新後的設定估算。

### 2.24 來源目錄重置回報（v10.0.37）

- 移植 upstream `d0375f39`。`reset --source-dir` 找不到來源登錄和符合的用量時回傳離開碼 1，並略過重建。
- 依 upstream `acd2f99a` 補上 Copilot App 與 CLI 的跨來源根目錄回歸測試。Antigravity 已有同等覆蓋。

### 2.25 每日趨勢費用與 GPT-6.3 Astra（v10.0.38）

- 每日趨勢圖顯示各工作階段的預估費用。空間不足時錯開、旋轉或隱藏標籤，工具提示仍顯示費用。隱藏總 Token 後依快取用量調整縱軸。
- `pricing.csv` 新增 GPT-6.3 Astra 標準、Batch API 費率及 Cursor 估價。一般 API 請求的輸入含快取超過 272,000 token 時，整筆套用長上下文費率。
- 保留唯讀定價檢查，不移植上游自動產生價格列的門檻解析及 GitHub Actions。

## 3. 版本與發行

- Cargo 與 npm 版本為 `10.x.y`；release tag 為對應的 `v10.x.y`。不可重用 upstream 的 `v1.x.y`。
- 目前 fork 版本為 `v10.0.38`，原始碼選擇性同步至 upstream `v1.11.1`（`f896e227`）。
- 本次發行資產為 macOS `aarch64-apple-darwin` 與 `x86_64-apple-darwin` 的 `.tar.gz`、`.dmg` 及 `SHA256SUMS`；不建置或發布 Linux 二進位，也不發布 npm Registry 套件。
- 發行包內容：執行檔、`static/`、`shell/`、`scripts/`、`pricing.csv`、`README.md`、`LICENSE`、`VERSION`。
- `scripts/get.sh` 與 npm 安裝器從 `fun-ed/TokenUsageInsights` 下載。
- 流程細節見 `.agents/skills/token-usage-insights/SKILL.md`。

## 4. Upstream 同步規則

每次從 upstream 移植後，都要依本節清除不符合本規格的內容，才能 commit。

### 4.1 移植方式

- 先在遠端檢視 upstream commit 與 diff，逐項挑選。不可整包 merge 或 rebase。
- 每個移植項目各自一個可審查的 commit，訊息註明 upstream commit。
- 衝突一律以本規格為準：本機優先、`v10.x.y`、多 profile、總覽、fork 下載來源。

### 4.2 必須移除或拒絕

| 類別 | 處理 |
|---|---|
| CI/CD | 不引入 `.github/workflows/`、release workflow、Dependabot、自動發佈設定。`.github/workflows/` 保持不存在或為空。 |
| Windows 腳本與安裝 | 不引入 `*.ps1`、`*.bat`、`*.cmd`、Windows installer、Windows service runner、Scheduled Task、MSI/zip 資產。 |
| Windows 程式碼 | 不引入新的 `#[cfg(windows)]`、`cfg!(windows)`、`target_os = "windows"` 分支、Windows 路徑處理或 Windows 專用測試。混合平台的變更只取 Linux/macOS 部分。 |
| Windows 文件 | 不引入 Windows 安裝說明、截圖或 README 段落。 |
| 其他語系 README | 只保留 `README.md`、`README.zh-TW.md`、`README.zh-CN.md`。 |
| 發行來源 | 不可把 `get.sh`、npm 安裝器或 README 連結改回 upstream。 |
| 版本號 | 不可採用 upstream 的 `1.x.y` 版本或 tag。 |

### 4.3 同步後檢查

```sh
git ls-files .github | rg workflows            # 應無輸出
git ls-files | rg -i '\.(ps1|bat|cmd)$'         # 應無輸出
git diff <base>..HEAD -- . ':!*.md' | rg '^\+' | rg -n -i 'cfg\(windows|cfg!\(windows|target_os = "windows"|powershell'   # 應無輸出
rg -n 'doggy8088' scripts npm README*.md package.json   # 應無輸出
```

另外要跑 `AGENTS.md` 規定的 Rust 與 npm 驗證。

## 5. 既有殘留清除紀錄

- v10.0.8 已移除 Rust 與看板中所有 Windows 分支，包括 `cfg(windows)`、`cfg!(windows)`、Windows 行程查詢、PowerShell 服務 runner、ZIP 發行包、`.exe` 命名、`%USERPROFILE%` 展開、WSL `cmd.exe` 開啟瀏覽器、Windows 路徑正規化與相關測試，也移除了 `zip` 相依套件。
- v10.0.8 起 `src/updater.rs` 的 `GITHUB_OWNER` 為 `fun-ed`，`update` 與背景 auto-update 只查詢本 fork 的 release。
- 之後不得重新引入上述任何項目；同步 upstream 時依 §4 檢查。

## 6. 待改善項目

### 6.1 Devin 模型定價與 models.dev 對應

狀態：待實作。2026-11-10 於 v10.0.30 核對，使用者要求保留作為後續改善，不在本次發行修改計價。

目前 `src/reporting.rs::record_usage` 只有 OMP 使用 `calculate_omp_usage_cost`，能依模型 ID 查找 models.dev。Devin 使用一般名稱比對，尚未完整對應 models.dev 的 `provider/model`，主要依賴 `pricing.csv`。models.dev 收錄某模型，不代表 Devin 已使用該筆價格。

- 當日 `https://models.dev/api.json` 未收錄 SWE 1.6／1.7、SWE 2 Lightning、SWE 2／Flash 或 Adaptive。SWE 1.6／1.7、SWE 2 Lightning 已有內建官方牌價；Muse Wonder 1.0 在 models.dev 有收錄，目前 Devin 仍使用內建牌價。
- `devin models list --format json` 已公布 Adaptive 每百萬 Token 輸入／快取讀取／輸出為 US$0.50／0.10／2，內建牌價尚未補上。SWE 2／Flash 僅列 `Free`，繼續維持未定價，不推論歷史呼叫為零元。
- 後續先重新取得 Devin CLI 清單與 models.dev 目錄，逐項核對正規化名稱、provider、數值費率與價格來源。釐清 Devin 費率與其他 provider 的差異，再決定映射及備援順序；不可直接沿用 OMP 的來源回報費用 fallback。
- 涵蓋 `fast`、`lightning`、`priority`、Fusion 等變體，保存思考強度並避免誤套其他型號或速度的價格。缺少可靠費率時維持未定價，避免讓費用合計看起來完整。
- 驗收須列出當前模型清單的已對應、內建備援與未定價項目，並測試別名、速度變體、provider 費率差異、models.dev 離線與未知模型；維持本機來源唯讀及來源隔離，不改寫歷史原始用量。

主要修改範圍為 `src/devin.rs`、`src/pricing.rs`、`src/reporting.rs`、`pricing.csv` 及對應測試。實作時更新本規格與 `.agents/skills/devin-cli/SKILL.md` 的計價契約。
