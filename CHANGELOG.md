# 變更記錄

本文件記錄 TokenUsageInsights 各正式版本的實際變更。內容依 Git 標籤間的提交記錄與檔案差異整理，格式參考 [Keep a Changelog](https://keepachangelog.com/zh-TW/1.1.0/)，版本編號遵循 [Semantic Versioning](https://semver.org/lang/zh-TW/)。

## [未發行]

## [10.0.38] - 2026-12-17

### 新增

- 每日趨勢圖在長條與工具提示中顯示各工作階段的預估費用。標籤會依空間調整位置，隱藏總 Token 後，縱軸依快取用量縮放。
- 新增 GPT-6.3 Astra 標準與 Batch API 費率及 Cursor 估價。輸入含快取超過 272,000 token 時，整筆 API 請求套用長上下文費率。

## [10.0.37] - 2026-12-12

### 修正

- `reset --source-dir` 指向未登錄且沒有符合用量列的路徑時，試跑與正式執行都以離開碼 1 結束。
- 補上 Copilot App 與 CLI 的跨來源根目錄回歸測試，並說明搬移 Antigravity 或 Copilot 逐字稿可能使同一份用量計算兩次。

## [10.0.36] - 2026-11-30

### 新增

- `sources` 依 Agent 與來源根目錄列出用量和會話筆數。啟動日誌列出實際載入的 `additional_sources`，標示缺少或重複的目錄。
- `reset` 可試跑並預覽影響。預設重置同步游標後重新掃描，保留用量、匯入、hook 游標與遷移標記。
- `config.yaml` 的 `pricing.models` 支援設定模型單價或別名。看板在下次讀取時套用新費率，並在費用標準表標示設定來源。
- `--help` 顯示版本、設定檔搜尋順序與新指令用法。

### 發行

- 選擇性同步 upstream v1.11.0。提供 Apple Silicon 與 Intel 的 macOS 壓縮檔、DMG 與 `SHA256SUMS`。

## [10.0.35] - 2026-11-26

### 新增

- 看板新增獨立的 VS Code Agent 分類。由本機 VS Code Agent Host 啟動的 Copilot SDK 會話會重新歸屬，沿用既有逐筆用量、逐字稿與搜尋索引流程，總覽只計算一次。
- 一般 Copilot CLI、Copilot App、VS Code 擴充套件聊天與外部會話維持各自的分類。

## [10.0.34] - 2026-11-26

### 新增與修正

- 可搜尋歷史提示詞、助理回覆、工具請求與工具回應，依 Agent 與日期篩選，並跳到命中的會話訊息。全文索引限本機查詢，獨立存放於擁有者專用目錄。
- Antigravity 同時收集 CLI 與桌面 App 原生會話，以來源徽章區隔同名會話。舊版已匯入同一 App 來源的歷史用量會保留並重新標記。
- OMP 以 models.dev v1 `cost.tiers` 支援長上下文分級計價。

### 發行

- 選擇性同步 upstream v1.10.0，發行 Apple Silicon 與 Intel 的 macOS 壓縮檔、DMG 與 `SHA256SUMS`。

## [10.0.33] - 2026-11-22

### 新增與修正

- 補上 GPT-6.2 Sol 與 GPT-6.2 Astra 的標準、長上下文、Batch 與 Cursor 隨附定價。提示 Token 超過 272,000 時採用長上下文費率。
- 將 Antigravity CLI 的 `gemini-pro-orchestrator-neon` 顯示為 Orchestrator (Neon)，補上標準與 Batch 費率，並更新既有 SQLite 紀錄中的模型別名。
- 手動定價檢查支援 Antigravity 官方文件新版 Planner 表格。

### 發行

- 選擇性同步 upstream v1.8.2，發行 Apple Silicon 與 Intel 的 macOS 壓縮檔、DMG 與 `SHA256SUMS`。

## [10.0.32] - 2026-11-20

### 新增與修正

- 會話詳情新增可搜尋的對話檢視，並顯示助理回覆。Claude 載入請求快照時略過歷史對話的重複副本。
- 看板新增日、月、年、區間快速切換按鈕，區間提供週預設與自訂起訖日。
- 新增 Gemini 4 Neon 和 Low、Medium、High、Extra 的標準與 Batch 隨附牌價。

### 發行

- 選擇性同步 upstream v1.8.1，發行 Apple Silicon 與 Intel 的 macOS 壓縮檔、DMG 與 `SHA256SUMS`。

## [10.0.31] - 2026-11-18

### 新增與修正

- 選擇性移植 upstream v1.7.0。Copilot App 對帳本機事件檔與 SQLite 的逐次呼叫，補匯只有事件檔的新會話，保留父子身分與推理強度，並修正快取寫入及推理 Token 被重複計入總量的問題。
- 匯入依回合涵蓋範圍判斷重複與衝突，看板顯示略過的衝突筆數，Prompt 搜尋可在資料刷新時延續查詢。
- 更新 Antigravity 模型別名及 Gemini 4 Carbon／Hydrogen、Orchestrator 和 Claude Mythos 5.2 隨附定價，保留 fork 既有 Fable 5.2 Fast 定價。手動定價檢查依 Antigravity 官方模型清單核對。

### 資料與發行

- SQLite 啟動時正規化會話與父層 ID，更新用量唯一索引，並新增 `import_batches.skipped_conflicts`。既有 Claude／OMP 多來源與 Devin CLI 行為保留。
- 發行 Apple Silicon 與 Intel 的 macOS 壓縮檔、DMG 與 `SHA256SUMS`。

## [10.0.30] - 2026-11-10

### 修正

- Devin CLI 改用本機保存的官方 Devin 標誌，統一側欄與共用助理圖示，並以白底確保深色介面清楚可見。

## [10.0.29] - 2026-11-10

### 修正

- 修正 Devin 失敗呼叫將 `input_tokens` 記為 `null`、其餘 Token 為零或缺值時，整個來源停止匯入的問題。略過沒有任何用量的呼叫，正常呼叫繼續匯入；非空的無效數值仍回報錯誤並保留既有資料。
- 新增對應 SQLite fixture，並以隔離資料目錄對真實 Devin 來源執行唯讀匯入驗證。保留 v10.0.28 的功能、模型費率與相依更新。

## [10.0.28] - 2026-11-10

### 新增

- 新增 Devin CLI 本機用量來源，唯讀 `~/.local/share/devin/cli/sessions.db` 的 `sessions` 與 `message_nodes`；遵循 `XDG_DATA_HOME`，`DEVIN_DIR` 可覆寫來源 root。只採用本機逐次呼叫用量、metadata 中的模型與 effort，不呼叫雲端 API、不重複計入 ATIF，並依來源隔離 identity 與 request/message 去重。
- 依 Devin 官方 `devin models list --format json` 牌價新增 SWE 1.6／1.7、SWE 2 Lightning 與 Muse Wonder 1.0 定價。SWE 2 與 SWE 2 Flash 只公布 Free tier，沒有數值 USD 費率；未公布的模型維持未定價，不從來源 USD 或 ACU 推算費用。
- 依 [Anthropic 官方定價](https://platform.claude.com/docs/en/about-claude/pricing) 新增 Fable 5.2：每百萬 Token 輸入／快取讀取／輸出為 US$8／0.20／40，Fast 為 US$16／0.40／80；標準模式 Batch 欄位為 US$4／0.10／20。沿用既有模型比對與快取寫入計價規則。

### 相容性與發行

- Devin 沿用既有資料庫 schema，新增助理類型、來源設定與設定 API 欄位。更新現有版本範圍內的 Rust 相依，包括 Tokio 1.54.1、Serde 1.0.229 與 serde_json 1.0.154，未新增直接相依套件。
- 發行範圍為 Apple Silicon／Intel macOS `.tar.gz`、DMG 與 `SHA256SUMS`；不發布 Linux 二進位或 npm Registry 套件。費用為估算，不代表實際帳單。

## [10.0.27] - 2026-11-06

### 修正與改善

- 選擇性移植 upstream `v1.6.2...v1.6.5` 的 `dac0cb4`、`45592af` 與 `12c0133`。新增 MiMo-V2.6-Pro／Flash 與 Kimi K3.1 Pro 隨附定價，修正 Kimi K3.1 Pro 缺少專屬規則時的成本高估；保留 models.dev 優先與模型別名比對。
- `copilot-search-a`、`copilot-search-b` 與 `Unknown Model` 缺少定價時略過警告，保留 Token 統計、已有定價與來源回報的費用；其他未知模型仍提示一次。
- 新增模型大小寫、provider 前綴、`:cloud` 別名與各 Token 費率測試，擴充逐筆及累計用量的警告回歸測試。

### 相容性與發行範圍

- 不變更 SQLite schema、API、環境變數或安裝方式；保留多 profile、總覽與本機資料邊界。不移植 upstream CI/CD、版本號或發行設定。
- 發行 Apple Silicon／Intel macOS 的 `.tar.gz`、DMG 與 `SHA256SUMS`；不發布 Linux 二進位或 npm Registry 套件。費用為估算，不代表實際帳單。

## [10.0.26] - 2026-10-31

### 新增與改善

- 選擇性移植 upstream `v1.5.1...v1.6.2` 的週／自訂區間報表與後續修正，支援 ISO 週、最長 366 天的日期區間、模型 Session 下鑽與網址還原。保留總覽及多 profile 來源隔離。
- Antigravity 原生會話支援巢狀子代理階層、名稱、角色與跨代理訊息時間軸；將子代理描述檔納入同步指紋，後續同步重新解析仍存在的會話。
- CLI 新增明確指定的 Azure Blob SAS 匯出與 HTTPS URL 匯入；一般使用維持本機優先，不自動上傳，也不回顯 URL 簽章。
- 新增選用 Docker 看板，以獨立磁碟區分開檢視匯入資料，預設只綁定 `127.0.0.1`。
- 新增手動官方定價檢查腳本及離線測試。檢查只產生報告，不改寫價格、不建立 issue、不安裝排程。

### 修正與相容性

- 修正報表切換的遲到回應覆蓋、區間重新整理通知、匯入後重載、匯出行為與文字轉義。
- 依 upstream `bb56169` 修正 GPT-5.6 Sol／Terra／Luna、Daybreak／Reserve 別名、GPT-5.4-mini 與 Gemini 3 Flash Preview 牌價，保留 fork 的 models.dev 規則；更新 `rustls` 至 `0.23.46`。
- 不採用 upstream 版本號、Windows 程式碼、CI/CD、PR 管理技能或發行來源。總覽停用單一會話詳情入口；歷史 Daybreak 研究補註 Global／Cursor 費率差異。

### 發行範圍與限制

- Cargo／npm、lockfiles、三份 README 與 fork 規格同步為 `10.0.26`。發行 Apple Silicon／Intel macOS 的 `.tar.gz`、DMG 與 `SHA256SUMS`；不發布 Linux 二進位或 npm Registry 套件。
- Docker 腳本通過離線 mock 與建置輸入檢查，但尚未實際建置映像或啟動容器；Azure 未執行真實傳輸。CLI URL 參數可能出現在 shell history 或 process arguments，請使用短效、最小權限 SAS。

## [10.0.25] - 2026-10-29

### 新增與改善

- 選用整合頁新增 Magpie Gateway 唯讀用量檢視：依 `event.agent` 及 GMT+8 日期彙總，可在 Token 與 API 等效 USD 間切換。未知模型、cache write 或未定價請求明確列為未定價，不以 US$0 代替；所有顯示都不匯入既有報表。
- 選用整合頁新增 CodeBurn 的來源專屬 daily/model 視圖。只讀已安裝 CodeBurn 的 `daily-cache.v74.json`，顯示來源記錄的 `tzKey`、涵蓋日期、最後計算日、完整與 watermark 宣告、Token、calls 及 CodeBurn 估計 USD。
- ccusage 不會自動執行、安裝或呼叫 `npx`。使用者可自行選擇 `ccusage daily --json --breakdown` 輸出的 JSON，在目前瀏覽器頁面做唯讀解析；支援現行 `daily[].modelBreakdowns[]` 與舊版 `type=daily/data` 格式。

### 資料邊界與相容性

- CodeBurn 的 v74 是目前支援的 cache schema；其他版本會顯示為未支援，程式不會用檔名排序、修改時間或資料量猜測 active cache。CodeBurn 的 aggregate 時區與 cache metadata 只代表來源快取，不表示即時資料或帳單。
- ccusage 拒絕專案／session 報告、重複日期、無效欄位與非 JSON 匯入。`missingPricing` 會讓受影響日期與模型的 USD 顯示為未知，不將未知價格顯示為 US$0。
- Magpie、CodeBurn、ccusage 與既有 TokenUsageInsights 資料保持獨立；本版本不建立跨來源合計、去重、資料庫匯入或付款歸因。

### 發行範圍

- Cargo／npm、lockfiles、三份 README 與 fork 規格同步為 `10.0.25`。發行 Apple Silicon／Intel macOS 的 `.tar.gz`、DMG 與 `SHA256SUMS`；不發布 Linux 二進位或 npm Registry 套件。

## [10.0.24] - 2026-10-28

### 新增與改善

- 選擇性移植 upstream `8abd751`（v1.5.1）的 GPT-6.1 Terra Global／Cursor 定價。
- Global 每百萬 Token 輸入／快取讀取／輸出費率在 272K 以下為 US$1.00／0.05／5.00，超過為 US$2.00／0.10／7.50；門檻包含輸入與快取讀取，不含輸出。Cursor 使用 US$1.00／0.05／5.00。
- 價格表新增 Batch 短上下文 US$0.50／0.025／2.50 與長上下文 US$1.00／0.05／3.75。報表維持既有標準費率與 models.dev 優先規則，費用為估算。

### 相容性與發行範圍

- 保留多 profile、總覽與每日模型佔比，不變更資料庫、API、CLI 或環境變數；不引入 Windows、CI/CD 或 upstream 發行設定。
- Cargo／npm、lockfiles、README 與 fork 規格同步至 `10.0.24`。發行 Apple Silicon／Intel macOS 的 `.tar.gz`、DMG 與 `SHA256SUMS`，不發布 Linux 二進位或 npm Registry 套件。
- 擴充既有 GPT-6.1 測試，涵蓋 Terra 名稱變體、272K 邊界、快取跨界與 Global／Cursor／Batch 費率。

### 驗證與交付

- 475 個 Rust 單元測試、3 個整合測試、38 個 Node 測試、`cargo fmt --check`、Clippy `-D warnings`、`git diff --check` 及 fork 排除項目檢查通過；雙架構 release 建置零警告零錯誤。
- Apple Silicon／Intel 壓縮檔解壓後通過隔離安裝、CLI／API 版本、四筆 Terra 定價及空白 SQLite 驗證，DMG 完整性與 SHA-256 校驗通過。Intel 執行檔以 ad-hoc 簽章並透過 Rosetta 執行，未在實體 Intel Mac 驗證。
- 執行 `make install-local` 至暫存安裝目錄後，原子替換本機執行檔並同步資源，保留原 symlink。安裝檔案與 launchd 設定備份逐檔核對，SQLite 線上備份通過完整性檢查。
- 以 SIGTERM 平順重啟 `com.tokenusageinsights`；本機 CLI 與 `localhost:3003/api/version` 均確認 `10.0.24`，初始同步完成，pricing API 回傳四筆 Terra 隨附定價。

## [10.0.23] - 2026-10-23

### 新增與改善

- 選擇性移植 upstream `e81697a`，每日報表新增「使用的模型佔比」，顯示模型排名、會話數、總 Token 與估算費用，點選模型可展開當日 Sessions。
- 每日用量 API 新增 `models` 欄位；模型 Session API 接受 `YYYY-MM-DD`，保留既有年／月期間支援，拒絕無效日期。
- 重用既有模型彙總、計價與下鑽元件，保留總覽、Claude／OMP profile 來源隔離與 thinking effort，彙總維持在 blocking thread 執行。

### 相容性與發行範圍

- 不變更資料庫結構、環境變數或安裝方式。不移植 upstream CI/CD、Windows 內容或 `v1.x.y` 發行設定。
- Cargo／npm 版本、lockfiles、三份 README 與 fork 規格同步為 `10.0.23`。發行目標為 Apple Silicon／Intel macOS 的 `.tar.gz`、DMG 與 `SHA256SUMS`；不發布 Linux 二進位或 npm Registry 套件。

### 驗證與交付

- 475 個 Rust 單元測試、3 個整合測試與 38 個 Node 測試通過；`cargo fmt --check`、Clippy `-D warnings`、JavaScript 語法與 fork 排除清單檢查通過，雙架構 release 建置零警告零錯誤。
- Firefox 以隔離合成資料驗證每日模型彙總、滑鼠收合與鍵盤展開、同名 Session 的三來源隔離、profile badge 與 thinking effort。
- 兩種架構的壓縮檔解壓後通過隔離安裝、CLI／API 版本、配套資源、pricing API 與空白 SQLite 驗證；DMG 完整性與四個資產的 SHA-256 校驗通過。Intel 透過 Rosetta 執行，未在實體 Intel Mac 驗證。
- 本機執行 `make install-local`，同步配套資源至 `10.0.23`，恢復原安裝 symlink，並以新檔案原子替換執行檔後通過 macOS 簽章與 CLI 啟動檢查。更新前備份已驗證；未重啟常駐服務，既有程序仍為 `10.0.22`。

## [10.0.22] - 2026-10-22

### 修正

- 選擇性移植 upstream `dcad888`、`2797e2a` 的 Copilot CLI 修正。合併原生事件檔與 `session-store.db` 的逐筆呼叫並一對一去重，依實際 UTC 日期與時間保存用量，修正跨日續用與日內 K 線分布；相同時間、相同數值的不同呼叫仍分別保留。
- 首次同步依來源目錄自動核對歷史資料，不受舊游標限制。每個 session 獨立交易替換，保留手動匯入、其他來源與較完整的既有用量；來源尚未寫完、無法唯一配對或用量不足時保留原資料並重試。原始 Copilot 檔案維持唯讀，無須清除資料庫。
- 保留 fork 的 Copilot thinking effort：SQLite 每筆呼叫的已知 effort 隨來源配對保存，不從目前設定推測；只有事件檔且無已知 effort 的呼叫維持空值。未新增公開 API、資料表或環境變數。
- 額外補上審查發現的兩個回歸防護：來源耗時欄位的細微差異不再讓同一呼叫重複計數；SQLite 來源暫時缺席時，若事件檔無法保留既有呼叫或已知 effort，延後替換並重試，不只比較 Token 總量。
- 移植 upstream `8b8639a`：新增 Ollama `muse-spark-open` 與 `muse-spark-open:cloud` 的計價規則，輸入／快取讀取／輸出每百萬 Token 為 US$1.25／0.15／4.25，未公布的 Batch 費率維持 `N/A`。保留 fork 的其他模型牌價與 models.dev 比對規則。

### 驗證與交付範圍

- 475 個 Rust 單元測試、3 個整合測試與 38 個 Node 測試通過；`cargo fmt --check`、Clippy `-D warnings`、release build、`git diff --check` 與 fork-spec §4.3 排除檢查通過，編譯零警告零錯誤。
- 修正額外來源整合測試的啟動競態：以 `/api/version` 的 `initial_sync_completed` 等待所有來源完成首次同步，避免 Codex 已就緒、Pi 尚未匯入時提前匯出而回報 404。僅調整測試等待條件，不改變產品同步行為。
- Cargo／npm 版本、lockfiles、三份 README 與 fork 規格同步為 `10.0.22`。提供 Apple Silicon／Intel macOS 的 `.tar.gz`、DMG 與 `SHA256SUMS`，不發布 Linux 二進位或 npm Registry 套件。未修改 UI，未執行瀏覽器驗證。
- 雙架構安裝包通過架構、隔離安裝、CLI／API 版本、空白 SQLite、Ollama 牌價與 DMG 完整性檢查。Intel 透過 Rosetta 執行，未於實體 Intel Mac 驗證。
- 本機以 `make install-local` 更新 CLI 至 `10.0.22`，保留 symlink 並同步配套資源，更新前備份已驗證。未重啟常駐服務，其 `/api/version` 仍為 `10.0.21`；牌價已讀到新版，但 Copilot 逐筆修補要等新版程序啟動才會執行。

## [10.0.21] - 2026-10-21

### 修正

- Gemini 4 Argon 與 Low／Medium／High 標籤改用至 2026-11-30 的官方 Standard 優惠價，輸入／快取讀取／輸出每百萬 Token 為 US$2／0.10／10，Batch 顯示費率為 US$1／0.05／5。
- 補齊 MiniMax M3.1-Flash、DeepSeek Flash 的官方 ID／1017 版本標籤，以及 Claude Fable 5.1／Mythos 5.1 的估算牌價。DeepSeek 舊 Flash 別名更新為現行尖峰費率；Claude 5.1 快取讀取採輸入價的 2.5%，舊版 5 保留 10%。
- 新增模型名稱、個別 token 費率、Claude 快取寫入與 Gemini Batch 費率回歸測試。官方來源、Gemini 優惠到期、DeepSeek 離峰估算限制及 Pro 路由矛盾見 [快取費率查核](docs/research/2026-10-21-prompt-cache-pricing.md)。不更動資料庫或來源回報的費用；需要重新估算的歷史報表仍會套用目前牌價。

### 發行與驗證

- Cargo／npm 版本、lockfiles、README 範例與 fork 發行規格同步為 `10.0.21`；提供 Apple Silicon／Intel macOS 的 `.tar.gz`、DMG 與 `SHA256SUMS`，不發布 Linux 二進位或 npm Registry 套件。
- Rust 456 個單元測試與 3 個整合測試、Node 38 個測試通過；fmt、Clippy `-D warnings`、npm package dry run、雙架構 release build 與差異檢查通過，零警告零錯誤。
- 兩種架構均通過隔離安裝、CLI／API 版本、模型牌價與空白 SQLite 建立檢查，DMG 驗證與四個資產的 SHA-256 檢查通過。Intel 版透過 Rosetta 執行，未於實體 Intel Mac 驗證；未替換或重啟既有常駐服務。

## [10.0.20] - 2026-10-16

### 修正

- 會話列表、圖表標籤、詳情標題與模型會話清單隱藏 `<pasted_content ...>` 包裝，保留其中的文字。標題以 `<system-reminder>` 開頭且工作路徑含 `magpie` 時，改顯示 `Magpie`。不更動原始逐字稿、Harness 分類或 Token 統計。

### 驗證

- Rust 457 個測試與 Node 38 個測試通過；`cargo fmt --check`、Clippy `-D warnings`、npm package dry run 通過。Apple Silicon 與 Intel release build 零警告零錯誤。
- 本機 API 資料搭配新版 UI 的瀏覽器驗證：VPA 會話列表、提示文字與詳情標題均移除貼上包裝，符合路徑條件的提醒標題顯示為 `Magpie`。
- 兩種架構安裝包均通過隔離安裝、CLI 版本、API 與 SQLite 建立檢查；DMG 驗證通過。Intel 版在 Apple Silicon 上透過 Rosetta 執行，未於實體 Intel Mac 驗證。
- 本機 CLI 與 launchd 服務已更新為 `10.0.20`，保留既有 symlink、資料庫與來源探索設定。實際看板驗證標題清理與 `Magpie` 顯示正常，無瀏覽器錯誤。

## [10.0.19] - 2026-10-15

### 新增與改善

- 選擇性移植 upstream `v1.2.1...v1.3.2` 的 macOS／Linux 適用項目，保留本機優先、Claude／OMP 多 profile、額外來源、總覽與 `fun-ed` 發行來源。
- 移植 `457d8d0`：背景同步最新檔案優先、預載同步狀態、SQLite WAL，關閉程式時在目前檔案交易完成後立即停止；看板在啟動同步期間依 `/api/version` 的 `data_revision` 自動刷新。
- 移植 `e9fd923`：Antigravity CLI 不需 Status Line 或收集腳本，直接匯入原生會話的 Token 與模型；舊 `usage/` 記錄仍可匯入，同會話不重複計費。設定指南拆為 Antigravity 原生來源與 Copilot 收集器。
- 移植 `82b83c8`：Antigravity 原生會話從會話 metadata 還原工作目錄，既有記錄自動回補 CWD。
- 移植 `42fd4f3`：主題切換按鈕改為隨狀態變化的太陽／新月圖示。

### 修正

- 移植 `5037a1f`：月度網址切到每日時日期欄位不再留白；點每日分頁預設 UTC 今日，從月度表格點日期仍保留該日。
- 移植 `9a72368`：Cursor `state.vscdb` 缺少 `cursorDiskKV` 表時不再每次同步報錯。
- 移植 `547f8c7`：Antigravity 根目錄含符號連結時，舊 hook 與原生記錄仍能正確去重。

### 文件與相容性

- Cargo／npm 版本與 lockfiles 同步為 `10.0.19`；三份 README 更新發行說明並補 Antigravity 原生來源說明；`docs/fork-spec.md` 新增 §2.8 並將同步基準更新為 upstream `v1.3.2`；`npm test` 納入 Antigravity 設定指南測試。
- `/api/version` 新增 `syncing`、`initial_sync_completed`、`data_revision` 欄位；`usage_entries` 新增索引，無破壞性 schema 變更。不變更環境變數或安裝腳本。
- 未移植：Windows statusline 測試、Windows Clippy 修正、Windows 磁碟代號／UNC workspace URI 解碼、README.en/ja/ko、upstream 版本號與 tasks/ 紀錄，以及與 fork 側欄本地日期衝突的 `7d9a170` 建置日期。

### 驗證

- 454 個 Rust 單元測試、3 個整合測試、36 個 Node 測試通過；`cargo fmt --check`、Clippy `-D warnings`、npm package dry run、`git diff --check` 與 fork-spec §4.3 檢查通過。
- 隔離 `INSIGHTS_DIR` 實機驗證：啟動同步期間 `data_revision` 遞增、SQLite 為 WAL、同步中 SIGTERM 約 47 ms 結束、重啟後筆數一致，Claude／OMP profile 來源保留；看板月度切每日日期、月度表格點日期與主題切換正常，無 console error。
- 本機 Antigravity `brain/` 無資料，原生匯入由整合測試與 Node 測試驗證。
- Apple Silicon／Intel release build 零警告零錯誤；兩種架構安裝包通過隔離安裝、`/api/antigravity/pricing` 與 SQLite 建立檢查，Intel 版本於本機 Rosetta 執行。DMG `hdiutil verify` 與四個資產的 SHA-256 檢查通過。

### 發行資產

- macOS Apple Silicon 與 Intel CLI、完整 `.tar.gz` 安裝包、DMG 及 `SHA256SUMS`。未發行 Linux 二進位或 npm Registry 套件。

## [10.0.18] - 2026-10-11

### 新增與改善

- 選擇性移植 upstream `v1.2.0...v1.2.1` 的 macOS／Linux 適用項目，保留本機優先、Claude／OMP 多 profile、額外來源、總覽、thinking effort 與 `fun-ed` 發行來源。
- 移植 `ff258ab`：補齊 Global／Cursor 的 Claude Opus 5.5 Fast 與 Claude Sonnet 5.5 估算牌價。Opus 5.5 輸入／快取讀取／輸出每百萬 Token 為 US$4／0.20／20，Fast 為 US$8／0.40／40；Sonnet 5.5 為 US$2／0.10／10。這些是隨附估算規則，不代表實際帳單。
- 移植 `4aaa49a`：Claude Code 讀取每回覆的 `usage.speed`，Fast Mode 為 `model` 與 `model_id` 加上 `-fast`，套用對應價格；標準或缺少速度的舊資料維持原模型，已含後綴不重複追加。

### 修正

- Sonnet 5 的隨附費率修正為 US$2／0.20／10；移除既有 Opus 5.5 的 200K 分段，對齊上游標準牌價，避免長上下文估算過高。其他模型的上下文分段不變。
- 保留 fork 既有的 provider-aware 模糊比對與 models.dev 快取，新增短模型名稱及 Fast／標準模型回歸驗證，避免 `opus-5` 被誤配到 Opus 5.5 Fast。
- Claude parser 遷移升至 v3，重新解析仍存在的預設、profile 與額外來源逐字稿，補入 Fast Mode 模型。來源隔離、交易替換與重複同步冪等維持不變；失去逐字稿的歷史資料保留，無法補判其速度。
- Claude 詳情時間軸共用同一個 Fast Mode 模型轉換，避免資料庫模型加上 `-fast` 後，被判定與原始回覆模型不符而隱藏 thinking effort。沒有資料庫用量的回覆與同回覆多段文字也保留正確模型。
- 修正重新解析父會話會刪除舊版同父 ID 子代理歷史列的風險。v3 遷移從儲存的逐字稿檔名還原獨立子代理 identity，逐字稿識別避免與已有子代理列衝突；同步只替換當次仍存在的逐字稿及無路徑舊列，保留已消失子代理的用量。
- 移植 `023ff5c`，將 rustls 從 `0.23.44` 更新至 `0.23.45`，其餘相依維持原 lockfile。

### 文件與相容性

- Cargo／npm 版本與 lockfiles 同步為 `10.0.18`；更新三份 README 的發行說明、OMP profile 與本機 CLI 安裝方式。
- 更新 `docs/fork-spec.md` 的同步基準、計價與遷移邊界；修正 `docs/npm-publishing.md` 殘留的 Release workflow 敘述及 npm 資產前置條件；修正 landing page 文件不能直接以 `/public` 作為 Pages 分支來源的說明，區分原站網域與 fork 部署。研究文件保留歷史來源紀錄，不改寫成新價格宣告。
- 不變更資料表、HTTP API、環境變數或安裝腳本。未移植 Windows statusline、verbatim 路徑、PowerShell 測試、直接 base64 相依、CI/CD 或上游發行來源。

### 驗證

- 437 個 Rust 單元測試、3 個整合測試、34 個 Node 測試通過；`cargo fmt --check`、Clippy `-D warnings`、npm package dry run 與 `git diff --check` 通過。
- 隔離 API 驗證 default／profile／額外來源的同 ID 會話、Fast／standard／舊格式的費用與詳情 effort、總覽、v2 到 v3 重新解析、失去逐字稿的歷史資料保留，以及重複同步冪等。未操作正式使用者資料或重啟常駐服務。
- `make install-local` 安裝的 CLI 回報 `10.0.18`；Apple Silicon／Intel release build 零警告零錯誤，兩種架構安裝包都通過隔離安裝與 API 驗證，Intel 版本於本機 Rosetta 執行。DMG 完整性與四個資產的 SHA-256 檢查通過。

### 發行資產

- macOS Apple Silicon 與 Intel CLI、完整 `.tar.gz` 安裝包、DMG 及 `SHA256SUMS`。未發行 Linux 二進位或 npm Registry 套件。

## [10.0.17] - 2026-10-10

### 新增與改善

- 選擇性移植 upstream `v1.1.4...v1.2.0` 的 macOS／Linux 適用變更，保留 fork 的多 profile、額外來源、總覽、thinking effort 與 `fun-ed` 發行來源。
- 移植 `817e7af`、`43a0e0b` 的定價資料：新增 Gemini 4 Argon 與 Medium／High／Low 變體，以及 Claude Haiku 5.5 的 100K Prompt Token 分段費率與 Cursor 條目。費率沿用上游標準牌價，用於估算，不代表實際帳單。
- 移植 `30596c7`：月度與年度「最常活動的專案目錄」表格顯示各專案的估算費用。

### 修正

- 移植 `26ce703` 的 shell 變更：Antigravity 與 Copilot collector 使用同一次 UTC 時間讀取產生 timestamp 與每日 JSONL 檔名，保留原有增量寫入與同步狀態。
- 移植 `f60989e`：Claude 子代理使用獨立 Session ID，保留父子階層、workflow 與 `.meta.json` 中介資料，避免覆蓋主會話。忽略 workflow journal 與本機命令輸出，從 slash command 參數或自訂標題取得會話名稱，串流同一回覆採較完整的用量。
- Claude parser 遷移按來源重新解析仍存在的逐字稿，保留已失去逐字稿的歷史資料；同步與刪除維持 profile／額外來源隔離。孤立子代理仍顯示 badge，詳情可沿用列表的 nickname 與 role。
- 移植 `befa32c`：費用四捨五入後達 US$1,000 時顯示千分位整數，較低金額維持兩位小數。

### 相容性

- 不變更資料表、HTTP API、環境變數或安裝流程；Cargo 與 npm wrapper 版本同步為 `10.0.17`。
- 排除 Windows PowerShell collector 與測試、上游版本／發行文件提交；未引入 Windows、CI/CD、額外 README 語系或上游下載來源。

### 驗證

- Rust 435 個測試與 Node 34 個測試通過；Clippy、release build 零警告、零錯誤，`cargo fmt --check`、shell 語法與 npm package dry run 通過。
- 隔離 API 與 Firefox 驗證預設／profile 同 ID 子代理詳情、串流 Token、reasoning、重複同步，以及單一助理／總覽的月度與年度專案費用；瀏覽器無 console error。未操作正式使用者資料或常駐服務。

### 發行資產

- macOS Apple Silicon 與 Intel CLI、完整 `.tar.gz` 安裝包、DMG 及 `SHA256SUMS`。未發行 Linux 二進位或 npm 套件。

## [10.0.16] - 2026-10-05

### 新增與改善

- Thinking effort 改用附標籤圖示的獨立 badge，不再拼接到模型名稱。長模型名稱可縮短，effort 完整顯示；每日列表、總覽、月／年模型 Session 明細、詳情與各回覆採用同一呈現方式。
- OMP 的 effort 不限定供應商，涵蓋 Claude、OpenAI、GLM、DeepSeek 等模型。模型 ID 與計價規則維持不變。
- Claude Code 讀取 assistant event 捕捉到的 `effort`，優先採用同回覆的 `perTurnEffort`；重新解析仍存在的預設、profile 與額外來源 transcript，保留已失去 transcript 的歷史用量。
- Copilot App 詳情按來源、代理、回合及模型配對 effort；Copilot CLI 的代理／模型群組只有在所有紀錄都捕捉到一致 effort 時才顯示彙總標籤。CLI 缺少可靠的回覆關聯，因此不將彙總值套到個別回覆。

### 修正

- Codex 按 `turn_context` 順序更新 effort；缺漏或 null 清除前值，避免跨回合或跨模型誤配。
- 報表從同一筆實際 usage 取得顯示模型與 effort，避免零用量尾列蓋掉正確配對。Copilot 的混合或缺漏 effort 不再任選其中一值。

### 相容性與驗證

- 不新增資料表欄位；來源識別、路徑安全邊界與費用計算不變。不從模型名稱或目前設定猜測 effort。
- Rust 425 個測試、Node 27 個測試全通過；Clippy 與 release build 零警告、零錯誤。Firefox 驗證窄版明暗主題、總覽模型明細與各回覆標籤，effort 不截斷。
- macOS Apple Silicon 與 Intel CLI、完整 `.tar.gz` 安裝包、DMG 及 `SHA256SUMS`。未發行 Linux 二進位或 npm 套件。

## [10.0.15] - 2026-10-05

### 新增與改善

- OMP（oh-my-pi）Session 列表與對話時間軸以 `模型:thinking effort` 顯示實際思考強度，例如 `claude/opus-5-5:high`。同一段對話切換強度後，各回覆保留當時的 effort。
- 解析 OMP 的 `thinking_level_change.thinkingLevel`，寫入既有 `reasoning_effort` 欄位；`configured: auto` 不會取代實際值，缺值或獨立背景模型呼叫不會自行猜測。
- OMP parser migration 升至 v5，下次同步重新解析仍存在的預設、profile 與額外來源 transcript，補入舊紀錄的 effort。保留已無 transcript 的歷史用量，不重複計算 Token。

### 相容性

- 不新增資料表欄位；原始模型 ID、來源識別、模型彙總與費用計算不變。其他 Agent 的 effort 顯示方式維持原樣。

### 發行資產

- macOS Apple Silicon 與 Intel CLI、完整 `.tar.gz` 安裝包、DMG 及 `SHA256SUMS`。未發行 Linux 二進位或 npm 套件。

## [10.0.14] - 2026-10-04

### 新增與改善

- 移植 upstream `223d998`：`config.yaml` 新增 `additional_sources`，每種工具可追加多個資料根目錄，集中分析多個 `CODEX_HOME` 或雲端硬碟同步的其他電腦紀錄。啟動、背景同步與「立即同步」都會重新讀取設定，免重啟。
- 額外的 Claude Code 與 OMP 目錄各自成為獨立來源（`claude-source:<hex>`、`omp-source:<hex>`），與預設來源及 profile 並列；Session 列表以路徑末兩段標示來源，設定教學列出路徑與偵測狀態。
- 其他工具的額外目錄使用獨立同步游標；Codex 跨目錄彙整 `sessions` 與 `archived_sessions`，相同 rollout 副本只計一次並優先採用內容較完整者。對話明細可讀取額外目錄，保留路徑邊界檢查。

### 修正

- 移植 upstream `3e0e4c2`、`a24a4fa`：Session 列表的子代理改顯示自身交辦提示，不再沿用主代理名稱；Codex 子代理取 `agent_path` 對應的首次 `NEW_TASK` 正文，正文加密時改顯示任務名稱（路徑最後一段）。Codex 解析遷移升級為 v9，下次同步重新解析既有名稱，Token 不重複計算。繁簡中文標籤統一為「子代理」。
- 移植 upstream `23795fb`、`2670375`、`19a90ea`：模型展開清單的來源 badge 不再換行；Session 提示詞欄位加寬 40%（150px → 210px）；子代理樹狀連接線改用 CSS 邊框，不再覆蓋標籤。

### 相容性

- 未設定 `additional_sources` 時行為不變；`*_DIR` 仍決定主要來源，主要來源沿用既有同步游標。不變更資料表；移除來源設定不會刪除已匯入的用量。
- 只支援 `~`、`$HOME`、絕對與相對路徑（相對於設定檔所在目錄）；未移植 Windows 路徑與文件。設定檔格式錯誤時同步會回報設定檔路徑。
- 未移植 upstream `d98e43f`（Windows 整合測試 `SystemRoot` 環境）、`63a7f28`（fork README 無對應段落）與 v1.1.3／v1.1.4 版本號提交。

### 發行資產

- macOS Apple Silicon 與 Intel CLI、完整 `.tar.gz` 安裝包、DMG 及 `SHA256SUMS`。未發行 Linux 二進位或 npm 套件。

## [10.0.13] - 2026-10-04

### 新增與改善

- OMP 每次同步自動發現 `~/.omp/profiles/<name>/agent/sessions`，與原本 `~/.omp/agent/sessions` 的 default profile 一起匯入；新增 profile 不需要重新設定或重啟。
- 資料庫保留每個 profile 的獨立來源識別及同步游標，相同 Session ID 不會跨 profile 合併。Session 列表、模型明細、總覽及詳情顯示 Default 或 profile 名稱，設定教學列出各來源路徑與偵測狀態。
- Profile 使用既有 OMP 的 model usage、subagent 解析及 provider 計價；transcript 查找保留來源隔離與路徑安全檢查。

### 相容性與測試

- Default 保留 `source_kind='omp-session'` 與既有資料；profile 使用 `omp-profile:<name>` 及獨立 `source_dir_key`，不新增資料表或刪除歷史資料。
- 明確設定 `OMP_DIR` 時只讀指定 root，不掃描 profiles。用量讀取 session JSONL，不解析 blobs、agent.db 或 history.db。
- 通過 400 個 Rust 測試與 21 個 Node 測試；隔離資料庫及 Firefox 驗證同 ID 隔離、長 profile 詳情、執行中新增來源與重複同步。

### 發行資產

- macOS Apple Silicon 與 Intel CLI、完整 `.tar.gz` 安裝包、DMG 及 `SHA256SUMS`。未發行 Linux 二進位或 npm 套件。

## [10.0.12] - 2026-10-04

### 新增與改善

- Daily Session 明細可為 `Manifest / auto` 工作階段選擇估算費用模型：`glm-5.3`、`deepseek-v4.1-flash` 或 `glm-5.3-flash`；預設 `Manifest / auto` 為 US$0。
- 選擇會依助理、來源與 Session 身分保存，並套用於該 Session 的所有日期。這只改變估算費用，不會修改原始用量資料或原始模型顯示；費用仍是估算值，並非供應商帳單。
- 可切回預設零費用。設定與原始使用紀錄分開保存，同步重建或服務重啟後仍保留；混合模型 Session 只重新計算 `manifest/auto` 紀錄，總覽維持唯讀。
- 補齊 `glm-5.3` 離線備援費率，每百萬 Token 的輸入／快取讀取／輸出為 US$1.40／US$0.26／US$4.40。

### 相容性與測試

- 新增 Session 定價的來源隔離、保存、跨日期套用與清除測試；共通過 396 個 Rust 測試與 18 個 Node 測試。
- SQLite 啟動時自動新增 `session_pricing_assignments` 設定表與來源索引，保留既有使用紀錄；新增 Session 定價 API，不改變 CLI 參數或環境變數。

## [10.0.11] - 2026-09-30

### 修正

- 移植 upstream `00efcd3`（`v1.1.2`）的四筆 GPT-6.1 Sol 定價，新增 Global 短／長上下文與預設規則，以及 Cursor 的 `gpt-6.1-sol` 規則，修正該模型缺少價格規則而無法估算費用的問題。
- 每百萬 Token 的輸入／快取讀取／輸出費率，272K 以下為 US$2.00／US$0.10／US$10.00，超過 272K 為 US$4.00／US$0.20／US$15.00。門檻採計輸入加快取讀取，不含輸出；快取讀取費率為一般輸入的 5%。
- 價格表收錄 Batch/Flex 短上下文 US$1.00／US$0.05／US$5.00 與長上下文 US$2.00／US$0.10／US$7.50，報表仍沿用既有標準費率計算。

### 相容性與測試

- 保留既有 GPT-6 Sol 費率、models.dev 優先規則、多 profile 與總覽功能。未變更資料庫結構、環境變數、API、CLI 參數或安裝流程；不引入 upstream 版本號、其他語系 README、Windows 或 CI/CD。
- 新增 GPT-6.1 Sol 模型名稱、272K 邊界、輸入加快取跨界、純快取與 Global／Cursor 費率測試。

### 發行資產

- 從本機建置 Apple Silicon (`aarch64-apple-darwin`) 與 Intel (`x86_64-apple-darwin`) macOS CLI 二進位、完整 `.tar.gz` 安裝包及 DMG，隨資產附上 `SHA256SUMS`。未發行 Linux 二進位或 npm 套件。

## [10.0.10] - 2026-09-29

### 新增與改善

- 總覽（`all`）合併 upstream `4a5c3da`「全部 Agent」的功能，保留 fork 的側欄總覽按鈕、圖示與依總 Token 排名：
  - 日、月、年視圖的「Harness 使用排名與分佈」表取代原排名表，新增輸入、輸出、快取、費用、Token 與費用佔比、佔比條與合計列；點選 Agent 會切換到該 Agent 的同期報表。
  - 月度與年度新增依 Agent 堆疊的長條圖，可切換 Token／費用（預設 Token），點選長條可下鑽到該日或該月。
  - 月報與年報 API 的每個區段新增 `agents` 欄位（各 Agent 的 `total_tokens`、`cost_usd`、`sessions_count`）。
  - 總覽可開啟設定教學，列出所有資料來源與偵測狀態（Claude Code 含每個 profile），並可進入個別 Agent 教學後返回；手動同步在總覽也可使用。
  - 模型 Session 明細在總覽標示來源 Agent；`all` 不再列在前端 `assistantMeta`，避免被當成匯入目標或 Session 來源。
- 新增 Grok 4.7 定價規則（`pricing.csv`），涵蓋 200k 上下文門檻的短／長上下文費率、Low／Medium／High／Extra High 推理層級，以及價格為一般版 2 倍的 Fast 模式，共 30 筆 xAI API 規則。（移植 upstream `ec45ccf`）
- 看板辨識 `grok-4.7`、`grok-4.7-latest`，依推理層級顯示為「Grok 4.7 (High)」等名稱；`xhigh`、`extra_high` 等寫法統一顯示為「Extra High」。`grok-4.7-fast`、`grok-4.7-fast-latest` 顯示為「Grok 4.7 Fast」並套用 2 倍費率。

### 資料影響

- Grok 解析器版本提升至 `migration:grok_parser_v8`，啟動時重新解析既有 Grok Session，只更新模型、推理層級與未回報成本的估算值，不刪除 Session 或歷史資料。
- `usage_entries` 既有的 `usage_identity` 欄位（1.0.0 導入，預設空字串不需人工調整）自本次起由 Codex 的 rollout 檔案以檔名寫入穩定身分；啟動時會自動執行一次性遷移 `migration:codex_rollout_identity_v1`，回填既有資料並清除已無對應檔案的孤兒資料列（僅影響 `assistant_type = 'codex'` 且非匯入的資料列）。
- 新增部分索引 `idx_assistant_usage_identity`（`WHERE usage_identity <> ''`）以加速身分範圍的刪除；大型資料庫可顯著降低同步時的刪除耗時。
- 身分遷移另行建立兩個暫時索引（`tmp_codex_rollout_identity_guard`、`tmp_codex_rollout_import_identity`）並在同一交易內移除，遷移結束後資料庫結構與先前相同。
- 手動匯入的資料列（`import_source_id` / `import_batch_id` 非空）改由匯入批次管理：本機 Codex transcript 同步不再刪除或改寫其 `usage_identity`，rollout 遷移亦不會將其視為孤兒資料清除；「本機已存有此 rollout」的判定與重複副本清除也只採計本機資料列。

### 修正

- 月度趨勢圖的「每日會話數」折線改讀 API 實際提供的 `sessions_count`，不再因讀取不存在的 `total_sessions` 而完全空白；單一 Agent 與總覽都受影響。（移植 upstream `cff5141`）
- 自動忽略 `copilot-search-b` 缺少模型價格規則的錯誤提示，保留 Token 用量統計與既有成本計算；其他缺少價格規則的模型仍會提示。（移植 upstream `8a1d033`）
- Linux 上 `scripts/install.sh --service` 產生的 systemd 使用者單元不再把 `WorkingDirectory` 加上雙引號。systemd 不會剝除該值的引號，會回報 `WorkingDirectory= path is not absolute` 並拒絕啟動服務。現在只轉義 `%` 規格符；重新執行 installer 會就地修正舊單元並沿用既有 `PORT`／`HOST`。（移植 upstream `ee482ac`）
- 修正 Codex Session 在 `~/.codex/sessions` 與 `~/.codex/archived_sessions` 之間移動、或同一 Session 同時存在多個 rollout 檔案時，看板數字每隔幾秒在兩組數值間反覆跳動的問題（Issue #54，移植 upstream `462527e` 至 `822b3aa`）。
- 修正 Codex 同步可能誤刪匯入資料的問題：rollout 身分遷移與本地 transcript 清除流程現在一律排除 `import_source_id` / `import_batch_id` 非空的資料列，匯入批次的生命週期不再被本機檔案同步影響。
- 修正非 rollout 檔名的 `.jsonl`（例如 `notes.jsonl`、`history.jsonl`）被誤判為 rollout 身分而可能誤刪同名資料列的問題；現在僅接受 `rollout-` 前綴的檔名。
- 修正重複 rollout 副本的清除與 canonical 檔案的寫入分屬不同交易、導致讀取端可能觀察到短暫空窗的問題；副本清除已納入同一個交易，canonical 檔案為空、解析失敗，或檔案仍在寫入而含有無法解析的行時，都不會先行刪除既有資料與副本。
- 修正匯入資料列與本機 rollout 資料列佔用同一唯一鍵時，本機同步會因唯一鍵衝突而整批回滾、導致該 rollout 較新回合永遠無法寫入並每隔數秒重試失敗的問題；本機寫入改為 `INSERT OR IGNORE`，同鍵的匯入資料優先保留，其餘回合仍正常寫入。
- 修正舊版匯出檔（未含 `usage_identity`）匯入後與本機 rollout 資料列以不同身分並存、同一回合被重複計算的問題；匯入時會由 transcript 路徑推導 rollout 身分，身分遷移也會為既有匯入資料列補上身分（附 `NOT EXISTS` 保護，避免唯一鍵衝突中斷遷移）。
- 撤銷 Codex 匯入批次時會一併清除受影響 rollout 的同步狀態，下一次同步會重新解析該 rollout，將讓位給匯入資料的本機資料列補回。
- 修正舊匯出檔（未含 `source_kind`）匯入 Codex 資料時，因來源類型預設為 `legacy` 而無法與本機的 `codex-desktop` / `codex-cli` 資料列落在同一個唯一鍵、同一回合仍被重複計算的問題；匯入時會沿用本機既有資料列的來源類型，讓匯入列正確去重。
- 修正身分遷移的孤兒清除可能把僅有匯入資料的 Session 視為已追蹤，而誤刪本機無 transcript 路徑的舊資料列的問題；孤兒判定現在只採計本機資料列。
- 修正匯出檔帶有 `legacy` 來源類型時仍無法與本機資料列去重的問題；匯入時只要來源類型不是可辨識的 Codex 類型，就會改用本機既有資料列的來源類型。
- 修正 rollout 先匯入、後才被本機同步解析時，因來源類型不同而多出一筆重複資料列的問題；本機同步現在會讓位給同一 rollout 與回合的匯入資料，即使來源類型不同。
- 修正「本機是否已存有某個 rollout」的判斷把匯入資料列一併算入的問題；同步狀態現在只反映本機資料列，全部回合都由匯入批次提供的 rollout 會以既有的空內容標記記錄狀態，避免每個同步週期重複解析，撤銷匯入後下一次同步即補回本機資料列。
- 修正 canonical 檔案因正在寫入或損毀而無法完整解析時，仍可能被視為該 rollout 的唯一來源的問題；此時若副本能完整解析且涵蓋更多回合，會改由該副本提供資料，避免新資料庫永久漏掉整個 rollout 的用量。
- 修正只解析到部分內容的 rollout 仍會以「已同步」狀態記錄、進而在後續週期被當成可安全刪除副本的問題；解析不完整的狀態不再觸發副本清除，直到 canonical 檔案能完整解析。
- 修正 rollout 身分判定未檢查副檔名，導致同名的非 `.jsonl` 檔案（例如 `rollout-x.txt`）與真正的 `rollout-x.jsonl` 共用身分而可能互相清除資料的問題；現在只接受 `.jsonl` 副檔名（不分大小寫）。
- 修正舊版本遺留的跨來源重複資料列在該 rollout 的同步狀態已是最新時仍會永久重複計算的問題；身分遷移現在會清除與匯入資料屬於同一回合的本機資料列，讓同鍵的匯入資料優先保留。
- 修正身分遷移的孤兒資料清除未比對來源類型、可能把其他來源類型中同樣沒有 transcript 路徑的資料列一併刪除的問題；孤兒判定現在限定相同的 `source_kind`。
- 修正匯入時查詢本機既有資料列來源類型的語句未帶 `usage_identity <> ''`、無法命中部分索引的問題；大型資料庫改走 `idx_assistant_usage_identity`，避免逐筆掃描 `idx_assistant_type` 或 `idx_assistant_transcript_path`。
- 修正 rollout 身分遷移在大型資料庫上耗時過久的效能問題：遷移的三個相互關聯子查詢原先無法使用部分索引、退化成每個資料列各掃描一次全部 Codex 資料列，179,312 筆的資料庫會卡在同步中數十分鐘以上；遷移期間改為建立兩個非部分索引供其尋址並於交易內移除，同一資料庫的首次同步實測 74 秒完成。

### 測試

- 新增 `tests/install-systemd.test.sh` 與 `make test-scripts`，以 stub 的 `uname`／`systemctl` 在暫存目錄執行 `install.sh --service`，涵蓋一般路徑、含空白與 `%` 的路徑、舊版加引號單元升級與服務範本檢查。

### 相容性

- 同一 Session ID 的不同 rollout 檔案（續傳分段）改為各自保留資料列，報表由既有 Session 身分模型自動合併，每日、每月、年度、模型明細與時間軸的計算結果維持一致或更完整。
- 匯出／匯入格式新增選用的 `usage_identity` 欄位；缺少該欄位的既有匯出檔仍可正常匯入。

### 發行資產

- 從本機建置 Apple Silicon (`aarch64-apple-darwin`) 與 Intel (`x86_64-apple-darwin`) macOS 原始 CLI 二進位、完整 `.tar.gz` 安裝包及 DMG，隨資產附上 `SHA256SUMS`。未發行 Linux 二進位或 npm 套件。

## [10.0.9] - 2026-09-28

### 修正

- `scripts/install.sh --service` 在 macOS 升級既有 launchd agent 時，`bootout` 會在舊實例尚未卸載完成時就返回，緊接的 `bootstrap` 偶爾失敗並回報 `5: Input/output error`，導致服務停止。現在會等舊實例完全卸載（最多 60 秒），`bootstrap` 失敗時最多重試 5 次；仍失敗則以非零結束碼退出並提示手動指令。

### 發行資產

- 從本機建置 Apple Silicon (`aarch64-apple-darwin`) 與 Intel (`x86_64-apple-darwin`) macOS 原始 CLI 二進位、完整 `.tar.gz` 安裝包及 DMG，隨資產附上 `SHA256SUMS`。未發行 Linux 二進位或 npm 套件。

## [10.0.8] - 2026-09-28

### 平台與更新來源

- 全面移除 Rust 與看板中的 Windows 分支：Windows 行程查詢、PowerShell 服務 runner 與移交重啟腳本、ZIP 發行包解壓、`.exe` 執行檔命名、`%USERPROFILE%` 路徑展開、Windows 路徑正規化與相關測試。本 fork 只支援 macOS 與 Linux。
- Linux 開啟瀏覽器不再經由 WSL 的 `cmd.exe`，改用 `xdg-open` 與 `gio`。
- 自動更新與 `update` 指令改從 `fun-ed/TokenUsageInsights` 取得 release，不再查詢 upstream。
- 移除不再使用的 `zip` 相依套件。

### 文件

- 新增 `docs/fork-spec.md` 作為 fork 正式規格，README、AGENTS、專案 skill 與 Serena memory 改以此為準，並明訂 upstream 同步後必須移除 CI/CD 與 Windows 支援。

### 發行資產

- 從本機建置 Apple Silicon (`aarch64-apple-darwin`) 與 Intel (`x86_64-apple-darwin`) macOS 原始 CLI 二進位、完整 `.tar.gz` 安裝包及 DMG，隨資產附上 `SHA256SUMS`。未發行 Linux 二進位或 npm 套件。

## [10.0.7] - 2026-09-24

### 修正與改善

- 看板側欄日期改用瀏覽器本地日期動態更新，不再顯示硬編碼的舊日期；版本仍由目前執行中的服務提供。
- 修正 `scripts/get.sh` 的發行包安裝路徑，支援 `scripts/install.sh`；英文 README 補充從本 fork 下載及驗證 macOS CLI 的指令。
- 安裝版優先載入執行檔旁的靜態資源，並讓 Unix 更新器驗證發行包內真正的 `scripts/install.sh`，避免在建置主機上誤用原始碼資料夾或拒絕合法壓縮包。
- Claude Code 本地 JSONL 有新的檔案修改時間時，重新讀取已改名會話的 `custom-title` 並更新既有使用量列的名稱；本地檔案不存在時保留已匯入的歷史列。
- 會話表格欄位預設加寬，支援滑鼠拖曳或方向鍵調整欄寬並儲存在瀏覽器；窄畫面仍在表格內水平捲動。
- 移除 Windows 專用安裝、Collector、npm 下載與看板設定入口；大範圍 Rust 平台清理另行處理。

### 發行資產

- 從本機建置 Apple Silicon (`aarch64-apple-darwin`) 與 Intel (`x86_64-apple-darwin`) macOS 原始 CLI 二進位、完整 `.tar.gz` 安裝包及 DMG，隨資產附上 `SHA256SUMS`。未發行 Linux 二進位或 npm 套件。


## [10.0.6] - 2026-09-23

### 新增與改善

- 新增 GPT-6 Sol、Luna、Terra 與 Claude Opus 5.5 的離線定價規則，包含 Sol／Luna 的 272K 與 Opus 5.5 的 200K 長上下文分級。
- 修正舊模型簡短別名的價格比對，避免 `opus-5` 誤套用 Opus 5.5 費率。
- npm CLI 安裝器改從本 fork 的 GitHub Release 下載，不再誤用 upstream 的版本與資產。

### 上游同步

- 已檢視 upstream `v1.0.6`；該版本的功能修正僅涉及 Windows PowerShell 一行安裝，不移植至本 fork。發行版本維持 fork 專屬 `v10.x.y` 命名空間。

### 發行資產

- 提供 Apple Silicon macOS 的 DMG 與 CLI `.tar.gz`，附 `SHA256SUMS`；壓縮包不包含 Windows 腳本。本次未建置 Intel macOS 或 Linux 資產，npm 套件亦未發布。


## [10.0.5] - 2026-09-21

### 新增與改善

- 同步 upstream `v1.0.1` 的 MiniMax Code 支援。新增 `mcode` Agent，掃描 `~/.minimax/v2/sessions`，合併 `messages.jsonl` 與 `snapshots/*.jsonl`、依 `message_id` 去重並還原單一 Session 時間軸。
- 工作目錄與 Session 名稱會從 MiniMax Code 執行期 `runtime-state.sqlite` 唯讀取得；新增選用的 `MCODE_DIR` 與 `MCODE_STATE_DB` 路徑覆寫。

### 資料影響

- MiniMax Code 使用既有 `usage_entries` 資料表，以 `assistant_type = 'mcode'` 與 `source_kind = 'mcode-session'` 儲存，無資料庫結構遷移。未回報的費用由 `pricing.csv` 估算。


## [10.0.4] - 2026-09-20

### 變更

- 移除所有 GitHub Actions workflows。維護者在本機建置、驗證並手動上傳 GitHub Release 資產；npm 發布亦維持手動執行。
- 移除 README 五種語言的 Windows 安裝、服務、疑難排查與 Release 資產說明。專案文件只保留 Linux 與 macOS 的使用方式。

### 新增與改善

- Claude Code 除了預設 `~/.claude/projects`，也會自動掃描 `~/.claude-profiles/*/projects`。看板會顯示 Default 或 profile 名稱，設定視窗會列出各 profile 的資料夾。
- 新增唯讀「總覽」項目，跨所有助理與 Claude profile 彙整日、月、年報表，並依總 Token 顯示 Harness 使用排名。
- 英文與繁體中文 README 補齊 fork 安裝方式、Claude profile、總覽與 upstream 整合說明。
- README 改為說明價格會優先使用本機 models.dev 快取，並在無法取得或比對時使用 `pricing.csv` 規則；費用仍是估算，不等同供應商帳單。

### 變更

- Linux、macOS 與 Windows 安裝腳本、npm repository/bugs 中繼資料、README 範例與原始碼建置指令改用 `fun-ed/TokenUsageInsights`。
- 專案 skill 改放在 `.agents/skills/token-usage-insights/SKILL.md`。
- 發布標籤改用 `v10.x.y`，Cargo 與 npm 套件版本使用不含 `v` 的相同數字。

### 資料影響

- 既有 Claude 使用量的 `source_kind` 會從 `legacy` 更新為 `claude-default` 並重新同步。資料列會保留，不會刪除歷史使用量。

### 相容性

- `agent=all` 是唯讀總覽，匯入、匯出、設定與手動同步等單一助理操作不適用。
- 本次不新增資料表或環境變數。既有資料來源與單一助理 API 維持相容。

## [1.0.0] - 2026-09-14

### 新增與改善

- 看板側邊欄底部新增固定且水平置中的版本與日期標示；版本由後端 `GET /api/version` 讀取 Cargo 套件版本，終端機啟動橫幅亦使用相同來源，後續版本升級不需再修改前端字串。
- 建立完整 Session 身分模型，以助理類型、來源類型、來源目錄與 Session ID 隔離每日、每月、年度報表、模型明細、USER prompt 搜尋、工作目錄篩選、時間軸與 K 線成本，讓不同來源的同名 Session 可正確並存。

### 變更

- 將報表彙整、Session 身分、檔案解析、詳情重建與搜尋邏輯拆分為專責模組，統一日期查詢解碼、JSONL 掃描、路徑安全驗證、最新記錄決勝與 delta 用量彙總規則；HTTP handler 維持輸入驗證與回應轉換責任。
- 使用量匯出會保留 `source_dir_key` 與選用的 `usage_identity`；匯入會以完整來源身分建立穩定識別碼，既有未包含新欄位的匯出檔仍可匯入。

### 修正

- 修正不同助理、來源類型或 Copilot App 目錄共用 Session ID 時，資料可能在報表、清單、搜尋、抽屜、圖表或匯入流程被合併、覆寫或靜默略過的問題；Copilot App 時間軸現在只會解析資料列所屬且由本機同步登錄的來源目錄。
- 修正累計型用量的 Session 跨越月份或年份時，各期間桶重複加總累計值而放大 Token 與費用的問題；delta 型來源維持逐筆加總。
- 限制無資料狀態卡片的 Agent 圖示尺寸，避免 Antigravity 與 GitHub Copilot 點陣圖依原始尺寸覆蓋主要內容。

### 資料影響

- SQLite 啟動時會自動建立 `usage_source_directories` 資料表，以助理、來源類型與來源目錄鍵保存本機已驗證路徑，供 Copilot App 詳情與搜尋精確定位；不刪除或重寫既有使用量資料。
- 匯出 JSON 新增選用的 `usage_identity` 欄位並保留既有 `source_dir_key`；舊版匯出檔與既有匯入批次維持相容。

### 相容性

- 新增 `GET /api/version` 並在每日原始用量項目加入助理身分，皆為附加資訊；既有 HTTP 路由、CLI 參數、環境變數、資料來源目錄與 Release 資產格式維持相容。
- 本次沒有破壞性變更；資料庫新增表由啟動流程自動建立，不需人工遷移。

## [0.9.9] - 2026-09-14

### 新增與改善

- 強化看板啟動訊息：在互動式終端機以醒目的粗體亮色分隔橫幅顯示實際看板網址；非互動輸出維持純文字，不會在服務日誌中寫入 ANSI 控制碼。
- 手動於互動式終端機啟動時，連接埠監聽成功後會自動使用平台預設瀏覽器開啟看板。macOS 使用 `open`，Linux 依序使用 `xdg-open` 與 `gio open`，Windows 使用 `cmd.exe start`，WSL 則優先交由 Windows 預設瀏覽器處理並提供 `wslview`、`xdg-open` 後援；瀏覽器啟動失敗只會提示手動網址，不影響看板服務。

### 變更

- Linux systemd、macOS launchd 與 Windows 背景 runner 會明確設定內部服務模式標記 `TOKEN_USAGE_INSIGHTS_SERVICE=1`；程式同時要求標準輸入與標準輸出皆連接終端機，只有非服務的手動互動模式才會自動開啟瀏覽器。

### 相容性

- 本次不涉及資料庫結構、HTTP API、既有資料來源或公開設定介面的變更。手動互動式啟動新增自動開啟瀏覽器行為；背景服務與非互動模式維持不開啟瀏覽器。

## [0.9.8] - 2026-09-14

### 新增與改善

- 新增原地自動更新功能：`update`／`--update`／`-u` CLI 子命令可檢查並安裝最新版本，支援 `--check`（僅檢查不下載）、`--force`（強制重新下載覆蓋）與 `--target-version <TAG>`（指定版本）等參數；看板啟動後亦會依設定的間隔自動檢查更新，更新流程以 `.backup` 備份交易搭配 `.update.lock` 更新鎖執行，並在檔案替換前完成下載與 SHA256 校驗（比對 Release 的 `SHA256SUMS`）。
- 新增 `config.yaml` 設定檔與環境變數支援：可於資料目錄（預設 `~/.token-usage-insights/config.yaml`，Windows 為 `%LOCALAPPDATA%\TokenUsageInsights\config.yaml`）設定 `auto_update` 與 `update_check_interval`（天），並新增 `TOKEN_USAGE_INSIGHTS_AUTO_UPDATE`（預設 `true`）、`TOKEN_USAGE_INSIGHTS_UPDATE_INTERVAL_HOURS`（預設 `24`，有效範圍 1 至 87600）與 `TOKEN_USAGE_INSIGHTS_INSTALL_DIR`（自訂安裝目錄）環境變數；設定優先順序為命令列旗標（如 `--no-auto-update`）> 環境變數 > `config.yaml` > 預設值。
- 新增雙平台重啟移交協定：更新完成後由新版看板（Unix 由 systemd／launchd 監管重啟，Windows 由 `run-service.ps1` 或延遲重啟守護進程接手）完成健康確認，健康就緒即標記 `.committed` 並清理備份，啟動失敗則自備份自動回滾至先前版本；服務 runner 於健康驗證通過後才提交更新，並以 `.service_stop_requested` 要求看板優雅停機，Windows 服務管理器可依退出碼 75 接手重啟新版程序。
- 更新流程支援終止訊號取消（下載與校驗期間收到 SIGTERM／CTRL+C 即中止且不變更任何檔案），並於停機時等待背景日誌同步（含 SQLite 寫入）完成後才結束程序。
- 五種語言 README（正體中文、英文、日文、韓文、簡體中文）同步補齊自動更新子命令、`config.yaml` 設定檔、環境變數與 `--no-auto-update` 旗標說明。

### 修正

- 修復 Codex 工作階段耗時永遠顯示為「-」的問題（[#43](https://github.com/doggy8088/TokenUsageInsights/issues/43)、[#48](https://github.com/doggy8088/TokenUsageInsights/pull/48)）。解析 Codex transcript 中的 `event_msg/task_complete` 事件並累加已完成 task 的 `payload.duration_ms`，寫入資料庫的 `duration_ms` 欄位；更新 parser migration marker 至 `migration:codex_session_identity_v7`，觸發既有 Codex transcript 重新同步以補齊耗時資訊。
- 補充 DeepSeek V4.1-Flash（`deepseek-v4.1-flash`）定價規則，依 DeepSeek API 官方尖峰費率設定輸入 0.30、快取輸入 0.006、輸出 1.20 美元／每百萬 Token，修復該模型工作階段無法估算成本的問題。
- 修正更新流程多項韌性問題：非同步移交與延遲重啟的備份提交時機、已提交備份不再被誤回滾、服務重啟與停機的訊號協商、Windows 服務重裝時的設定與捷徑繼承，以及資料庫初始化異常時終止啟動並回滾。
- 修正 Windows 目標（`x86_64-pc-windows-msvc`）編譯失敗：回退重啟路徑改以 `Some(spec)` 傳遞已停止行程規格，回滾清單於非 Unix 平台改用不可變綁定，並補強 Windows 端命令列測試，使 Windows 建置與測試恢復零警告。
- 修正 Windows PowerShell 5.1 無法解析 PowerShell 腳本的問題：為 `scripts/` 下五個 `.ps1` 腳本（`build.ps1`、`get.ps1`、`install.ps1`、`run-service.ps1`、`test-windows.ps1`）加上 UTF-8 BOM。5.1 在沒有 BOM 時會以系統 ANSI 字碼頁解讀 UTF-8 內容，導致繁體中文訊息被誤判為引號而產生 ParserError（`test-windows.ps1` 12 個、`run-service.ps1` 6 個解析錯誤），`run-service.ps1` 更是由 Windows 工作排程器以 `powershell.exe` 啟動的實際執行路徑；同時修復 5.1 環境下中文訊息顯示為亂碼的問題。

### 安全性

- 更新下載於正式建置強制使用 HTTPS（僅測試環境允許 loopback HTTP），解壓與檔案替換前會拒絕符號連結、驗證備份清單完整性並阻擋解壓路徑穿越，避免惡意壓縮檔覆寫安裝目錄以外的檔案。
- 更新鎖改用作業系統檔案顧問鎖並搭配有界重試與 TOCTOU 防護，更新與回滾會獨占更新鎖；備份提交前須先通過健康驗證，回滾失敗將停止重啟並回報錯誤，避免留下無法啟動的安裝。
- Windows 服務更新改以 `safe_write_file` 寫入 PID 標記、以 Win32 原生 API 驗證行程歸屬，並限制只有標記持有者能移除標記；`update` 子命令在開發／原始碼目錄執行時會以退出碼 2 拒絕原地更新。

### 資料影響

- 資料庫新增 `system_metadata` 資料表（`key`／`value`／`updated_at`），用於保存最後一次更新檢查時間等系統狀態，升級後首次啟動即自動建立，不影響既有資料表。
- Codex 解析器遷移版本提升至 `migration:codex_session_identity_v7`，既有資料庫升級後會清除舊版同步游標並重新解析 Codex transcript，以補齊工作階段耗時。

### 相容性

- 自動更新預設啟用；若需維持舊行為，可設定 `TOKEN_USAGE_INSIGHTS_AUTO_UPDATE=0`、於 `config.yaml` 設定 `auto_update: false`，或啟動時加上 `--no-auto-update`。
- 原地更新僅支援已安裝環境（含 npx 安裝與 `install.sh`／`install.ps1` 安裝）；在開發或原始碼目錄執行 `update` 會受安全防護拒絕，僅 `update --check` 可正常查詢版本。
- 其餘 CLI 子命令、看板 HTTP API、資料來源目錄與既有環境變數皆維持相容，未安裝的使用者可續用 `cargo run` 或 npx 啟動。

## [0.9.5] - 2026-09-11

### 修正

- 修正 Windows 環境下 Grok 測試因混合路徑分隔符號（`/` 與 `\`）導致 SQLite 記錄比對失敗的問題，將測試中的工作階段目錄拼接全面改為跨平台的 `.join("sessions").join("work").join(...)`。

### 相容性

- 本次僅修正測試案例中的路徑拼接方式，不涉及資料庫結構、環境變數或執行檔行為變更。

## [0.9.4] - 2026-09-11

### 新增與改善

- 支援 macOS `launchd` 背景常駐服務安裝：`scripts/install.sh` 新增 `--service`、`--uninstall`、`--status` 參數與全域模式支援，自動建立並載入 `com.user.token-usage-insights.plist`，支援開機自動載入、異常自動重啟與標準／錯誤日誌輸出至 `~/.token-usage-insights/logs/service.log`（[#42](https://github.com/doggy8088/TokenUsageInsights/pull/42)）。
- 支援 Windows 常駐服務安裝與背景排程執行：`scripts/install.ps1` 新增 `-InstallService` 參數與非破壞性重裝邏輯，透過 Windows 工作排程器建立開機自動啟動的背景 runner（`scripts/run-service.ps1`）；支援日誌自動輪替（預設 10MB、最多保留 5 份歷史檔）、終端機動態大小監控、跨目錄重裝與隔離舊版排程任務，並提供服務狀態查詢與解除安裝支援（[#50](https://github.com/doggy8088/TokenUsageInsights/issues/50)、[#51](https://github.com/doggy8088/TokenUsageInsights/pull/51)）。
- 五種語言 README（正體中文、英文、日文、韓文、簡體中文）同步補齊 macOS launchd 服務與 Windows 工作排程服務的安裝、狀態查詢、日誌檢視與解除安裝說明。

### 修正

- 補充 xAI Grok 4.6 模型定價與模型辨識：`pricing.csv` 新增 Grok 4.6 一般版與 Low、Medium、High 推理層級的短／長上下文定價（共 12 筆規則）；`src/grok.rs` 辨識 `grok-4.6` 與 `grok-4.6-latest` 並依 reasoning effort 顯示推理層級名稱（[#47](https://github.com/doggy8088/TokenUsageInsights/pull/47)）。
- 將 Grok 解析器遷移版本升級至 `migration:grok_parser_v7`，確保現有資料庫升級時能清理舊版 v6 標記並重設同步狀態，使既有 raw `grok-4.6` 工作階段能正確重解析為標準化顯示名稱與推理層級。
- 補充 Muse Code 模型 `muse-spark-1.3` 與 `muse-spark-1.3-contributor` 的標準費率規則，修復 Muse 使用量記錄出現 `muse-spark-1.3-contributor` 時因缺少價格條目導致的「找不到可用的模型價格規則」錯誤。費率採 Meta 官方 model-catalog 牌價（標準版 `muse-spark-1.3` 輸入 1.25、快取 0.15、輸出 4.25 美元／每百萬 tokens；貢獻者優惠版 `muse-spark-1.3-contributor` 輸入 0.10、快取 0.002、輸出 0.20 美元）。
- 修復 GitHub Copilot Chat（VS Code）Session 的「快取讀取 Token」永遠顯示 0 的問題（[#41](https://github.com/doggy8088/TokenUsageInsights/issues/41)）。VS Code 的 `chatSessions` 檔案本身不記錄快取讀取數；看板現在會一併讀取 Copilot Chat 擴充功能寫入的 `GitHub.copilot-chat/debug-logs/<sessionId>/main.jsonl`，依 `user_message` 回合加總 `inputTokens`、`outputTokens` 與 `cachedTokens`，並以提示文字與時間戳配對到對應的聊天請求。
- VS Code Copilot Chat 的同步狀態現在會納入除錯記錄檔的大小與修改時間，確保擴充功能在聊天檔案寫入後數秒才刷寫的除錯記錄能在下一次同步被補上。

### 變更

- 有除錯記錄的 VS Code Copilot Chat 回合，輸入 Token 改為該回合所有模型呼叫的非快取輸入總和（原本只採用最後一次呼叫的 `promptTokens`），輸出 Token 為各呼叫輸出的總和，成本估算因此能依快取讀取費率計價；沒有除錯記錄的回合維持原有行為。

### 相容性

- Grok 解析器遷移至 v7，現有資料庫升級後首次啟動會自動重設 Grok 同步狀態並重新解析，不影響其他 Agent 資料。無環境變數變更。既有 VS Code Copilot Chat Session 會在下一次同步時依除錯記錄重新計算 Token。macOS 與 Windows 服務安裝為選用功能，不影響直接執行二進位檔或 npx 啟動。

## [0.9.3] - 2026-09-10

### 修正

- 修復在 PowerShell 7 (pwsh) 中執行 `npx token-usage-insights` 時，Windows 解壓步驟因 `Expand-Archive` 無法載入 `Microsoft.PowerShell.Archive`（`CouldNotAutoloadMatchingModule`）而安裝失敗的問題。npm 包裝改為優先使用 Windows 內建的 `tar.exe` 解壓 zip，備援改用 .NET `System.IO.Compression.ZipFile` API，並在呼叫 `powershell.exe` 時移除從 pwsh 繼承的 `PSModulePath`，不再依賴 `Microsoft.PowerShell.Archive` 模組。

### 相容性

- 本次僅變更 npm 包裝的 Windows 解壓流程，不涉及資料庫結構、環境變數或 Release 資產格式變更。

## [0.9.2] - 2026-09-10

### 修正

- 補上 `gpt-reserve` 定價規則，依 `gpt-5.6-luna` 費率計算使用成本，修復對應 Session 無法估算成本的問題。
- 補上 `MAI-Code-1.1-Flash` 定價規則，並涵蓋小寫、大小寫與 Picker 變體名稱，修復相關使用量成本計算失敗的問題。

### 相容性

- 本次僅新增定價規則與回歸測試，無資料庫結構、環境變數或安裝流程變更。

## [0.9.1] - 2026-09-09

### 變更

- 將 npm 套件作者名稱更新為 `Will 保哥`，使套件中繼資料與目前維護者身分一致。

### 修正

- 補齊五種語系 README 的 Muse Code、Cursor 與 GitHub Copilot App 支援資訊，加入資料來源、零設定使用方式、Cursor 與 Muse Code 說明、Windows 路徑、深層連結、CLI Agent 值、`MUSE_DIR` 與疑難排查命令；並將介面 Agent 數量、語系數量及 v0.9.0 單一執行檔狀態修正為目前實際行為。
- 更新公開首頁的支援來源區塊，加入 Pi Coding Agent、OMP 與 Muse Code，將五種語系的來源數量同步修正為十種，並改用可存取的語意清單與桌面雙列、行動版橫向捲動配置。

## [0.9.0] - 2026-09-09

### 新增與改善

- 新增官方 npm 套件 `token-usage-insights` 的跨平台 npx 包裝：首次執行時依 Windows x64、Linux x64、Intel Mac 或 Apple Silicon Mac 下載同版本 GitHub Release，強制使用 `SHA256SUMS` 驗證完整壓縮包，再啟動原生 `token-usage-insights`；不依賴 npm 12 預設封鎖的安裝生命週期腳本。
- Release workflow 新增 npm Trusted Publishing job，使用 GitHub Actions OIDC、Node.js 24 與最新版 npm 發布，不保存長效 npm Token；首次上架前以 Repository variable 保持停用，並加入 npm 套件 CI、版本／tag／Release 資產檢查及發布後 npx 驗證。
- README 五種語言與 public 網頁新增 `npx --yes token-usage-insights` 啟動方式；public 安裝區加入 npx 分頁、Node.js 版本需求及鍵盤可操作的既有分頁互動。
- 新增正體中文 npm 首次上架與 Trusted Publishing 維護文件，列出 npm、GitHub Environment、Repository variable 的完整人工設定值、首次手動發布流程及常見錯誤排查。
- 新增 CLI `export-all [--out <path>]`，一次匯出資料庫中所有 Agent、所有日期的使用量記錄，保留既有匯出欄位與去重識別碼，支援檔案與 stdout 輸出。
- CLI `import --file` 自動依檔案辨識 Agent，一次匯入完整匯出檔的所有 Agent 與日期；`--agent` 改為選填，可用於篩選或補足舊檔的 Agent 資訊。匯入結果改為逐 Agent 的 JSON 陣列，維持既有檔案格式與重複匯入去重行為。

### 變更

- 將看板與 CLI 整合為單一 `token-usage-insights` 執行檔，無參數時啟動看板，並提供 `export`、`export-all`、`import` 子命令，以及主命令與子命令的 `--help`、`-h`。

### 資料影響

- `export` 與 `export-all` 的記錄欄位及既有 JSON 格式維持不變；完整匯出檔會依 Agent 與日期分組，`import` 仍沿用既有資料表與去重識別碼，不需資料庫遷移。

### 相容性

- 移除獨立的 `token-usage-insights-cli` 建置目標；既有指令與自動化腳本需改用 `token-usage-insights`。未使用獨立 CLI 執行檔的看板使用方式不受影響。
- `import` 的成功結果改為逐 Agent 的 JSON 陣列；依賴舊版單一結果物件的自動化需同步調整。
- npx 執行需要 Node.js 18.18 以上版本；原有 GitHub Release 壓縮包與一行安裝腳本仍可使用，且沒有新增應用程式執行階段環境變數。

## [0.8.3] - 2026-09-06

### 修正

- 修復切換 Coding Agent 類型時任意切換與自動回退月份／年份的問題：
  - 當使用者在特定月份（例如 2026-09）或年份下切換 Coding Agent（例如從 Antigravity 切換至 Pi coding agent），若目標 Agent 該月無數據，原本會自動降級回退至最新有紀錄的月份（如 2026-08），造成使用者操作體驗混亂與困惑。
  - 在 `fetchMonths` 與 `fetchYears` 中引入期間保留機制（`keepMonth` / `keepYear`），當所選月份或年份未在目標 Agent 的紀錄清單中時，自動按降冪排列將該期間補入下拉選單並維持選取，不再任意跳轉其他月份。
  - 當後端回應 404（該期間無紀錄）時，實作 `showNoDataForMonth` 與 `showNoDataForYear` 函式，顯示清晰友善的「此 Agent 於當月／當年無資料」提示卡片（如「Pi Coding Agent 在 2026-09 無資料」），並保留前置設定與重新整理按鈕，不再以錯誤彈窗（Toast）干擾或擅自回退歷史期間。
  - 在 `static/i18n.js` 中補充 `no_data_for_month`、`no_data_for_month_desc`、`no_data_for_year`、`no_data_for_year_desc` 多語系翻譯支援（含正體中文、簡體中文、英文、日文、韓文）。
  - 修復切換至無資料期間或後端回傳 404 時日期／月份標題載入旋轉指示器（Loading Indicator）未停止轉動之問題，並將指示器由日期左側移至右側以消除文字位移晃動：
    - 將 `setTitleMarkup` 中的旋轉圖示置於 `<span class="title-text">` 後方（右側），確保日期文字保持向左對齊且在載入前後維持零像素位移（0px shift），徹底杜絕畫面跳動。
    - 於 `.app-main` 樣式引入 `scrollbar-gutter: stable;`，避免內容增減造成縱向捲軸出現／消失時整個主看板頂部標題產生橫向晃動。
    - 新增 `clearTitleSpinner` 函式，於日報、月報、年報載入之 `finally` 區塊、無資料提示畫面及空狀態切換時確實移除 `.title-sync-icon`，並更新靜態資源快取版本號（`styles.css?v=30`、`app.js?v=61`）。
  - 修復切換語系時當前顯示之期間無資料卡片會被誤判為初始空狀態而重置為安裝設定教學卡片的問題，切換語系後立即以新語言正確刷新無資料提示。
- 修復切換至無數據助理時右側看板殘留前一助理數據的問題：
  - 當切換至未安裝或無任何使用日誌之助理（如 Grok Build）時，原本因保留當前日期與月度／年度清單為空直接返回，導致右側視圖未被隱藏，誤顯示前一個助理（如 Pi coding agent）的統計數據與圖表。
  - 在 `fetchDates` 中，當可選日期清單為空時，一律清空快取數據、重設日期選取欄位並強制切換至空狀態。
  - 在 `fetchMonths` 與 `fetchYears` 中，當清單為空且位於對應分頁時，清空當前數據並顯示空狀態卡片。
  - 在切換助理徽章點擊事件中，當助理變更時立即清空暫存數據、重設側邊欄指標卡片並顯示載入中遮罩，避免異步載入期間閃爍前一助理的殘留數據。
  - 新增 `resetMiniStats()` 工具函式，於空狀態與無資料時重置側邊欄當日彙整指標為預設值 `-`。
  - 在 `switchTab` 中完整同步空狀態容器與各視圖的隱藏狀態，避免切換分頁時空狀態失效。

## [0.8.2] - 2026-09-06

### 新增與改善

- 補充 OpenAI 於 2026-09-03 正式發布的 **GPT-6 Astra** 模型標準費率規則（含短上下文 `GPT-6 Astra (<272k)`、長上下文 `GPT-6 Astra (>272k)` 與預設規則條目），修復 Codex 使用量記錄出現 `gpt-6-astra` 時因缺少價格條目導致的「找不到可用的模型價格規則」錯誤。費率採 OpenAI 官方非邊際階梯牌價（Prompt ≤ 272K：輸入 10.00、快取 1.00、輸出 50.00 美元／每百萬 tokens；Prompt > 272K：輸入 20.00、快取 2.00、輸出 75.00 美元；批次 API 50% 牌價）。
- 補充 `gpt-daybreak-blue-latest` 與 `gpt-daybreak-blue` 模型費率規則，費率完全等同於 `gpt-5.6-sol`（輸入 5.00、快取 0.50、輸出 30.00 美元／每百萬 tokens），修復對應 session 成本計算失敗的問題。
- 新增未定價模型日誌去重抑制機制：在 `src/handlers/mod.rs` 引入執行緒安全之全域紀錄 `WARNED_PRICING_MODELS`，對同一未定價模型（如 `copilot/auto` 或各類地端模型）在執行期間僅於首次發生時輸出警告日誌，徹底解決相同模型在連續 Turn 與每次聚合請求中連續重複輸出「計算成本失敗」刷屏的問題。
- 新增單元測試驗證 `GPT-6 Astra` 長短上下文階梯切換、`gpt-daybreak-blue` 費率對照，以及未定價模型單次日誌抑制機制，並加入實際 turn 用量的回歸斷言。
- 新增 GPT-6 Astra（`docs/research/gpt-6-astra-pricing.md`）與 GPT-Daybreak-Blue（`docs/research/gpt-daybreak-blue-pricing.md`）定價研究文件。

### 相容性

- 本次僅補充模型價格規則、日誌輸出抑制、單元測試與研究文件，無資料庫結構、環境變數或安裝流程變更。

## [0.8.1] - 2026-09-06

### 新增與改善

- 補充 Google 於 2026-09-02 正式發布的 **Gemini 3.8 Flash** 模型標準費率規則（含 Base、Medium、High、Low 四種思考層級變體），修復 Antigravity 使用量記錄出現 `Gemini 3.8 Flash (High)` 時因缺少價格條目導致的「找不到可用的模型價格規則」錯誤。費率採 Google 官方標準牌價（輸入 1.50、快取輸入 0.15、輸出 7.50 美元／每百萬 tokens；批次 API 0.75/0.075/3.75 美元）。
- 新增單元測試驗證 `Gemini 3.8 Flash` 各思考層級與 API 識別碼 `gemini-3.8-flash` 皆能正確套用費率，並加入實際 turn Token 用量的回歸斷言。
- 新增 Gemini 3.8 Flash 官方定價研究文件（`docs/research/gemini-3-8-flash-pricing.md`），記錄官方公布費率與思考層級費率推導說明。

### 相容性

- 本次僅補充模型價格規則、單元測試與研究文件，無資料庫結構、環境變數或安裝流程變更。

## [0.8.0] - 2026-09-02

### 新增與改善

- 新增支援 **Muse Code**（由 Meta 提供的 Muse Spark 模型驅動的 Coding Agent），完整涵蓋 Token 使用量分析與 Session 還原。新增 `src/muse.rs` 解析器，讀取 `~/.local/share/muse/sessions/YYYY/MM/DD/<session_id>/session.jsonl` 的 `model_completed` 事件並還原 `input / cached / output / reasoning` Token；以 `runtime.user_intent.accepted` 首句提示產生會話名稱，並支援日期分片掃描與 `MUSE_DIR` 環境變數自訂。
- 資料庫同步新增 `get_muse_dir()` 與 `sync_muse_usage_logs()`，沿用 `pi / omp / grok` 共用的 `sync_pi_family_usage_logs` 增量機制（`sync_state` + `transcript_path` 去重），確保重跑不重複寫入。
- 前端新增 Muse Code 徽章（`static/index.html`）、`assistantMeta.muse`（`Muse Code` 品牌色 `#3b82f6` 整段高亮）與 `assistantAliasMap` 別名（`muse-code` / `muse_code` / `musecode` 等），並在 `static/i18n.js` 為 zh-TW / zh-CN / en / ja / ko 五語系補齊 `muse_header_description` 與 `assistant_muse`，使副標題正確顯示為「本地監控與分析您的 Muse Code 的 Token 消耗與會話詳細數據」並以品牌色標示。
- `pricing.csv` 依官方 `model-catalog` 新增 `muse-spark-1.2`（輸入 1.25 / 快取 0.15 / 輸出 4.25）與 `muse-spark-1.2-contributor`（0.10 / 0.002 / 0.20），單位 1M Tokens，對應 Meta 公開成本。
- CLI 工具 `src/bin/token-usage-insights-cli.rs` 同步支援 `--agent muse` 的匯入／匯出、別名正規化與說明文件；同步更新 `static/app.js` 的 Agent 切換與搜尋邏輯。

### 修正

- 修正 Muse 在 macOS 上因 `dirs::data_local_dir()` 指向 `~/Library/Application Support` 而漏掃 `~/.local/share/muse/sessions` 的問題；`get_muse_dir()` 改為優先檢查 `~/.local/share/muse/sessions` 是否存在，避免資料為 0。
- 修正 Muse `recorded_at` 時間戳單位錯誤（誤以 nanoseconds 解析導致 date 落在 1970-01-21），改以 microseconds 優先並加入 2020-2100 合理性檢查，同步修正 `src/timeline.rs` 的同類轉換，使 `2026-09-01` 等日期的統計與時間軸正常顯示。
- 修正先前 `pricing.csv` 中 Muse 模型的佔位價格，改為與官方成本一致。

### 資料影響

- `usage_entries` 新增 `assistant_type='muse'` 與 `source_kind='muse-code'` 的資料；既有 8 個 Agent 的資料與索引（`assistant_type, source_kind, session_id, turn_no, usage_identity`）保持不變，無需遷移。
- 既有 `muse` 的錯誤日期資料（1970）會在下次增量同步時由 `sync_state` 重新寫入正確日期，無需手動清理（已於驗證期間清理）。

### 相容性

- 新增選用環境變數 `MUSE_DIR`，未設定時自動偵測 `~/.local/share/muse`；既有 `ANTIGRAVITY_DIR`、`COPILOT_DIR` 等維持相容。
- `GET /api/:assistant/*` 對 `muse` 完全相容，既有前端路由與匯入匯出流程不受影響。

### 其他

- 完成 `cargo fmt` / `cargo clippy --all-targets --all-features` / `cargo test`（143 項）零警告驗證，並以本機真實 `~/.local/share/muse` 資料（220 筆 turn，`GET /api/muse/usage/2026-09-01`）驗證統計與費用估算正確。

## [0.7.5] - 2026-08-30

### 新增與改善

- 新增支援兩個 Agent 類型：**Pi Coding Agent**（<https://pi.dev/>）與 **OMP**（<https://omp.sh/>，Pi 的開源分支）。兩者共用相同的樹狀結構 JSONL session 格式（`<dir>/agent/sessions/**/*.jsonl`），新增 `src/pi.rs` 共用解析器與 `src/omp.rs` 薄封裝，並整合進資料庫同步（`sync_pi_usage_logs` / `sync_omp_usage_logs`）、API handlers、Session 時間軸重建與 CLI 工具；兩者的成本一律直接讀取 session 每個 turn 自行回報的 `usage.cost`，不需要額外的 `pricing.csv` 估算。
- 前端新增 Pi／OMP 的 Agent 徽章、原創 Logo（`pi-logo.svg`／`omp-logo.svg`，避免使用官方商標圖檔）、設定精靈內容，並補齊 zh-TW／zh-CN／en／ja／ko 五語系文案。
- 「AGENT 類型」側欄圖示改為 4 欄 × 2 列的格線排列（`repeat(4, minmax(0, 1fr))`），因應圖示數量增加到 8 個仍維持整齊排版。
- 各 Agent 專屬副標題（首頁描述文字）現在會將該 Agent 的產品名稱以品牌色標示（新增 `agent-name-highlight` 樣式與 `highlightAgentName()`），並修正 Pi／OMP 繁簡中文副標題缺漏「的」字的文法問題。
- 5 份 README（README.md／README.zh-CN.md／README.en.md／README.ja.md／README.ko.md）同步補上 Pi Coding Agent 與 OMP 的說明段落（總覽、setup 需求表、Windows 原生路徑表、專屬設定章節、環境變數表）。
- 靜態檔案伺服器（`/static` 與 fallback 路由）一律附加 `Cache-Control: no-cache` 標頭，強制瀏覽器每次都向伺服器重新驗證（仍透過既有的 ETag／Last-Modified 條件式請求機制回傳 304，不增加頻寬成本），避免部署更新後使用者因瀏覽器快取仍看到舊版 JS／CSS。

### 修正

- 修復 OMP session 檔案因在 `{"type":"session",...}` 標頭前多一行 `{"type":"title",...}`，導致 `read_session_header()` 只讀取檔案第一行而抓不到 `cwd`／`session_id`，畫面顯示為「Unknown CWD」的問題；改為掃描前 10 行尋找 `type == "session"` 的項目。
- 修復 OMP 的 `model_change` 事件使用 `"model"` 欄位（Pi 使用 `"modelId"`）而未被 Session 時間軸解析辨識，導致「Model changed to X」系統訊息遺漏的問題。
- 修復 Pi／OMP usage 資料中的 `usage.reasoning`（推理 Token 數）未被解析、恆為 0 的問題。

以上變更均已通過 `cargo build --release --all-targets`（零警告）、`cargo test`（346 項全數通過）、`cargo clippy --all-targets --all-features`（零警告），並以本機真實 `~/.pi`、`~/.omp` 資料驗證同步結果正確。

## [0.7.4] - 2026-08-28

### 新增與改善

- 切換日期、月份或年份時顯示「資料載入中…」提示層，內容區淡化並停用互動，資料抵達後立即替換；同一期間重整（即時監控、重新整理按鈕）不遮蔽內容，僅在標題顯示旋轉同步圖示提示。
- 日／月／年報載入加入請求序號保護：快速切換期間時僅讓最新一次請求的結果生效，舊回應不再覆蓋新畫面，也不再閃現過期的錯誤通知；同一期間已在載入時不重複發送請求。
- 新增 `loading_data` i18n 鍵（zh-TW／zh-CN／en／ja／ko 五語），並更新靜態資源快取版本號。

### 修正

- 修復在月／年報分頁時誤呼叫日報 API 的問題：網址上的 `month`／`year` 查詢參數先前會被誤當日期請求，404 後閃現「無資料」畫面蓋掉月／年報；現在改為重載當前期間或重建清單。
- 修復月／年報表「最常活動的專案目錄」與「使用的模型佔比」雙欄卡片在常見視窗寬度下，右側卡片被表格 `min-width` 撐出可視範圍且無法捲動找回的問題，改為上下堆疊。

### 效能

- 新增 `PreparedPricingRules`：價格規則標籤（長文閾值、Claude 判定）於載入時一次性解析，日／月／年報聚合計價不再對每筆 usage 反覆執行字串剖析，顯著降低大量 usage 聚合的 CPU 耗時。

### 其他

- `make run` 改為先建置 Release 並直接執行二進位、`make dev` 改為 Debug 版本快速迭代、`make run-release` 等同 `run`，並同步更新說明文字。

## [0.7.3] - 2026-08-27

### 修正

- 補充 GLM-5.3-Flash 模型的標準費率規則，修復對應 session 成本計算擲回「找不到可用的模型價格規則」的問題。定價採 Z.ai 官方標準牌價（輸入 0.15、快取輸入 0.03、輸出 0.50 美元／每百萬 tokens），並新增單元測試驗證 `glm-5.3-flash`、`glm-5.3-flash:cloud`（Ollama 雲端路由）與 `GLM-5.3-Flash`（大小寫變體）三種名稱格式皆能正確套用定價。

## [0.7.2] - 2026-08-27

### 修正

- 補充 Gemini 3.7 Flash 模型（含 Base、Medium、High、Low 四種思考層級變體）的標準費率規則，修復對應 session 成本計算擲回「找不到可用的模型價格規則」的問題。新增單元測試驗證思考層級定價，並附上 API 定價研究文件。

## [0.7.1] - 2026-08-25

### 修正

- 修正只安裝 GitHub Copilot CLI（未安裝 Copilot Desktop App）時，主控台每 5 秒重複輸出「找不到 data.db」警告造成洗版的問題。缺少 `data.db` 屬 CLI-only 用戶的正常狀態，現在改為整個執行期間僅提示一次，並註明屬正常狀態。
- 修正 CLI-only 用戶的 Copilot CLI agent reconciliation 被整個跳過的問題。先前 `data.db` 不存在時會直接放棄校正，導致 subagent 用量永遠停留在 hook 合併列；現在改以空的 App session registry 照常執行拆分校正。App session 的歸類仍以 CLI transcript 存在與否把關，不會被誤判。
- 補充 Cursor Composer 2.5 兩種速度層級（`composer-2.5`、`composer-2.5-fast`）的模型價格規則，修復對應 session 成本計算擲回「找不到可用的模型價格規則」的問題。先前計算失敗的 turn 不會自動補算，需重新匯入或重算該 session 才會顯示成本。

## [0.7.0] - 2026-08-11

### 新增與改善

- 看板支援以網址查詢參數直接開啟指定狀態的畫面：`agent` 指定 Coding Agent、`tab` 指定日 / 月 / 年視圖、`date` 指定日期、月份或年份，並新增 `dir`（每日視圖工作目錄篩選，支援完整路徑、`~` 家目錄寫法與唯一路徑尾碼比對）與 `chart`（每日圖表類型 `kline` / `trend`）參數。切換 Agent、視圖、日期、工作目錄或圖表類型時網址會自動同步，方便加入書籤與分享連結。五種語系的 README 皆已補上用法說明。

### 修正

- 修正每日視圖工作目錄篩選的尾碼比對，改以路徑分隔邊界為準並統一不分大小寫，避免誤配較長的目錄名稱。
- 通知訊息改用 `textContent` 寫入，消除 XSS 注入風險（CodeQL `js/xss-through-exception`）。
- 補充 kimi-k3 模型價格規則，修復成本計算失敗的問題。

## [0.6.4] - 2026-08-08

### 修正

- 修正 GitHub Copilot CLI 與 App 工作目錄 (CWD) 無法顯示的問題。CLI Agent 覆蓋原本含 CWD 的 hook rows 時硬編碼 `cwd = NULL`，App 路徑也從未設定 CWD。現在改從 `session-store.db.sessions` 表取得 CWD，並新增一次性回填遷移補齊既有資料。

### 資料影響

- 新增 `migration:copilot_cwd_backfill_v1` 一次性遷移：掃描 `usage_entries` 中 `assistant_type = 'copilot'` 且 `cwd IS NULL` 的記錄，從 `session-store.db.sessions` 補填工作目錄，不影響其他助理資料。

## [0.6.3] - 2026-08-07

### 新增與改善

- 新增 Claude Opus 5 模型定價規則。
- 完成五語系文件（繁中、簡中、英文、日文、韓文）與網站介面本地化。
- 整理一頁式介紹頁總結並完成 GitHub Pages 發佈設定。
- 調整首頁 footer 版面與課程連結呈現。

### 修正

- 修正每日 Token 摘要重複計算的問題，避免同一 Session 跨多筆記錄時總量被加倍。
- 容錯處理 VS Code Copilot 聊天記錄中的未成對 UTF-16 代理字元（lone surrogate），避免解析時發生 panic。

## [0.6.2] - 2026-08-01

### 新增與改善

- 支援 GitHub Copilot App（Tauri 桌面應用）的 Token 使用量同步，自動讀取 `~/.copilot/data.db` 與 `~/.copilot/session-store.db`，依 Session、Turn、Agent 與模型保存 `assistant_usage_events`，並以 `source_kind = "copilot-app"` 與 CLI / VS Code 區分；Session 清單以 `App` 標示來源。新增 `COPILOT_APP_DIR` 環境變數自訂 App 資料目錄。
- 新增 Grok Build 助理支援，掃描 `~/.grok/sessions` 的 `updates.jsonl`，提供每日、月度、年度統計、Session 清單與時間軸還原。
- 支援 Grok Build 的 provider usage、model alias、reasoning effort、快取讀取與 context-only snapshot，並在 Session 清單標示 `Usage` 或 `Context` 來源。
- 模型用量明細新增 Session 下鑽，可從每日、月度與年度模型統計直接查看對應 Session。
- 看板匯出會依目前報表範圍輸出完整日、月或年資料；CLI 同步支援 `YYYY`、`YYYY-MM` 與 `YYYY-MM-DD`。
- 匯入改為逐筆依 `timestamp` 決定日期，可一次匯入跨日、跨月或跨年的完整檔案。
- 新增 `HOST` 環境變數控制看板綁定位址，啟動訊息會顯示實際可連線網址。

### 變更

- Grok Build Session 若包含 provider 回報成本，統計頁面會優先使用該成本；只有 context snapshot 時才依 xAI API pricing 估算。
- Cursor 會從本機 `state.vscdb` 的 `agentKv` 記錄歸因實際模型與 Mode；無法唯一比對時保留為未知模型，避免錯誤歸因。
- Session 清單改依實際時間排序，統一各來源時間戳解析。
- 費用統計改依每筆資料的實際模型計算，不再以整個 Session 的單一模型套用價格。

### 資料影響

- SQLite `usage_entries` 新增 `reported_cost_usd` 欄位，並以一次性 migration 重新解析既有 Grok Build Session；不會刪除其他助理的資料。
- Copilot App 會依來源目錄、Session、Turn、Agent 與模型隔離記錄，並清理舊版可能合併的資料；既有匯入批次與其他助理資料不受影響。

### 相容性

- 新增 `GROK_DIR`、`COPILOT_APP_DIR`、`CURSOR_STATE_DB` 與 `HOST` 環境變數；既有助理識別碼、API 與資料目錄維持相容。
- 匯入檔案的頂層 `date` 與 CLI `--date` 僅保留作為批次標籤；資料實際日期一律由每筆 `timestamp` 決定。

### 修正

- 防止匯入檔案被寫入不同 Agent，保留來源驗證、重複資料去重、批次追蹤與撤銷能力。
- 修正 Claude 快取寫入費用、每日舊格式用量彙整，以及多模型 Session 的成本計算。
- 新增 Claude Opus 5 與 Gemini 3.6 Flash 費率，並移除已下架的 Grok 模型定價。
- 修正非 Codex 長上下文模型的計價門檻，改由 `pricing.csv` 動態解析各模型的實際門檻，並將 Gemini 3.1 Pro 與 Claude Opus 4.6 的門檻修正為 200K。
- 修正 Gemini 3.1 Pro 的快取價格，改用 Google Standard Context caching 的 0.20／0.40 美元費率。
- 修正模型名稱 contains fallback，優先套用最具體的模型 base，避免 `GPT-5.4-mini-picker` 誤用 `GPT-5.4` 價格。
- 修正 Copilot App 與 CLI 同一 Agent 使用多個模型時可能合併或覆寫用量，以及 CLI 總量暫時不符時錯誤推進同步游標的問題。
- 修正 Grok Build provider cost、headless 快取輸入、同回合多模型歸因、未知模型與時間軸 EOF 回合的解析行為。
- 保留 `grok-build-0.1` 的獨立歷史定價規則，避免誤套 Grok 4.5 定價。

## [0.6.1] - 2026-07-26

### 修正

- 修正 Windows 上既有 Codex transcript 路徑使用不同大小寫或斜線格式時，重新同步可能無法移除舊路徑記錄，造成同一 Session 留下重複資料的問題。
- transcript 路徑會以正規化鍵進行跨格式比對，刪除資料時則使用資料庫保存的原始路徑精確命中索引。

### 相容性

- Windows、macOS 與 Linux 的既有 Codex Session、API、資料庫結構及 `CODEX_DIR` 設定維持相容，不需要手動遷移。

## [0.6.0] - 2026-07-26

### 新增與改善

- Codex 用量收集擴充至 Codex Desktop，並在每日 Session 清單以 `Desktop` 或 `CLI` 標記來源。
- 同時掃描 `~/.codex/sessions` 與 `~/.codex/archived_sessions`，納入作用中及已封存的 Codex Session。
- 保存 Codex transcript 提供的 cache-write Token，讓快取寫入統計更完整。

### 修正

- 修正 Codex Session 封存後因 transcript 移動至 `archived_sessions` 而無法同步或開啟時間軸的問題。
- 修正 Session 從封存狀態還原後，既有同步狀態可能讓資料庫保留舊 transcript 路徑的問題。
- 修正大量 Codex transcript 會讓啟動同步阻塞 HTTP 服務的問題；看板現在會先開始監聽，再於背景執行增量同步。
- 修正背景同步逐檔掃描全部 Codex 資料列，並重複解析沒有 Token 事件之 transcript 的效能問題。

### 資料影響

- 新增一次性 Codex 來源分類遷移；下次同步會重新掃描既有 Codex transcript，將可辨識的記錄分類為 Desktop 或 CLI。
- 自動建立 `(assistant_type, transcript_path)` 複合索引，加速 transcript 路徑查詢與重建。
- 沒有 Token 事件的 Codex transcript 會以同步狀態標記為已檢查；後續只有檔案大小改變時才重新解析，不會新增虛構的用量資料。

### 相容性

- `codex` 助理識別碼、既有 API 與 `CODEX_DIR` 環境變數維持相容；Codex Session 的 `source_kind` 會由 `legacy` 更新為可辨識的來源值。
- 資料庫索引與同步狀態會自動建立，不需要手動遷移或調整安裝設定。

## [0.5.0] - 2026-07-20

### 新增與改善

- 在「今日會話列表」加入工作目錄下拉選單，自動彙整當日所有 Session 的工作目錄、正規化路徑並去除重複。
- 選取工作目錄後，同步篩選每日摘要、側欄快速統計、Token 與成本指標卡、K 線圖、趨勢圖及 Sessions 清單。
- 將使用者家目錄前綴縮寫為 `~`，並支援 Unix 與 Windows 路徑格式，縮短選單、列表、時間軸與設定資訊中的路徑顯示。
- 調整 Sessions 標題、工作目錄選單與提示詞搜尋欄的響應式排版，避免長路徑或窄螢幕造成控制項擠壓。

### 變更

- 工作目錄篩選不寫入瀏覽器持久化儲存空間；重新整理頁面、切換日期或手動重新載入每日資料時，會恢復顯示整天資料。
- 即時資料更新與圖表模式切換會保留當下工作目錄篩選，避免操作過程中突然重設。

### 相容性

- 每日明細 API 新增 `home_dir`，Session 摘要新增 `total_requests`；既有欄位與端點維持相容。
- 資料庫結構、環境變數與安裝流程沒有變更，不需要資料遷移或設定調整。

## [0.4.1] - 2026-07-16

### 修正

- 修正透過一行安裝腳本安裝後，從 `~/.local/bin/token-usage-insights` symlink 在任意工作目錄啟動時，無法定位套件內 `static/` 資源而結束的問題。
- 資源定位會先解析執行檔的真實路徑，並在解析失敗或原始路徑不同時保留既有搜尋路徑作為備援。

### 相容性

- 既有 API、資料庫結構、環境變數與安裝流程維持相容。

## [0.4.0] - 2026-07-16

### 新增

- 在「今日會話列表」加入 USER 提示詞搜尋，可不區分大小寫搜尋當日所有 Session 的完整 USER 提示詞內容。
- 搜尋介面提供防抖、請求取消、符合筆數、無結果、部分檔案無法搜尋與失敗狀態，並在資料自動刷新時保留搜尋條件。
- 在 Session 列表最右側加入可排序的工作路徑欄位；過長路徑以省略號呈現，並保留完整路徑提示。
- 新增每日 Session 搜尋 API，支援 Antigravity、Copilot CLI、VS Code Copilot Chat、Codex、Claude Code 與 Cursor。

### 變更

- Session 名稱改為採用開頭連續 USER 提示詞中的最後一筆；若開頭只有一筆則維持第一筆，若開頭不是 USER 訊息則退回後續第一筆 USER 提示詞。
- 將一致的 Session 名稱選取規則套用至所有支援的本機助理來源。
- 更新前端靜態資源版本，確保瀏覽器載入新增的搜尋翻譯與工作路徑欄位。

### 資料影響

- 新增一次性同步遷移，重設受影響來源的同步狀態並依新規則重建 Session 名稱；既有用量資料不會直接刪除。

### 相容性

- 搜尋 API 為新增端點，既有 API、環境變數與安裝流程維持相容。
- 未新增破壞性資料庫結構變更。

## [0.3.2] - 2026-07-16

### 修正

- 側邊欄切換快捷鍵只在單獨按下 `Command+B` 或 `Ctrl+B` 時觸發。
- 同時按下 `Ctrl`、`Option` 或 `Shift` 等額外修飾鍵時，不再攔截作業系統或瀏覽器的既有快捷鍵。
- 保留輸入框、文字區域、選取欄位與 `contenteditable` 元素的按鍵排除行為。

## [0.3.1] - 2026-07-16

### 修正

- 不再同步沒有任何請求、模型或 Token 資料的空白 VS Code Copilot Chat 工作階段，避免灌高工作階段數並產生無效的模型計價警告。
- 新增一次性資料清理，精確移除既有的空白 VS Code Copilot Chat 佔位紀錄，同時保留具有實際用量的異常紀錄。
- 零 Token 工作階段直接以零成本處理；存在 Token 卻缺少模型時，改為回報明確的中繼資料錯誤。
- 修正 Copilot CLI 的 `inputTokens` 已包含 `cacheReadTokens`，卻再次計入輸入 Token 與費用的問題。
- 在 Copilot CLI 日誌同步、資料匯入、既有統一資料庫及舊版獨立資料庫遷移等路徑統一套用可重複執行的 Token 正規化。
- 統一每日、每月、年度與多助理統計的非快取輸入 Token 定義，移除前端重複扣除快取或額外加入推理 Token 的推算。

### 測試

- 新增空白 Copilot 工作階段、既有佔位資料清理、缺少模型計價、快取輸入正規化、匯入與資料庫遷移的回歸測試。

## [0.3.0] - 2026-07-15

### 新增

- 在每日用量加入可與 Session 趨勢圖切換的實驗性 Token K 線圖。
- 提供 5 分鐘、15 分鐘、30 分鐘、1 小時、2 小時與 4 小時六種時間刻度。
- 依事件時間彙整輸入、輸出及快取讀寫 Token，並在每個有效區間顯示估算費用。
- 加入 MA5 累積用量移動平均線、每小時 Token 斜率，以及加速、降溫或平穩的動能判定。
- 為高密度刻度加入最多 24 根 K 棒的可視視窗、拖曳、觸控板、滾輪、範圍滑桿、方向按鈕與鍵盤操作。

### 變更

- 每日資料邊界維持 UTC 00:00–24:00，圖表刻度、浮動資訊、Session 列表與對話時間則以瀏覽器本地時區顯示。
- 即時刷新會保留使用者正在檢視的歷史視窗；位於最新端時才會自動跟隨新資料。
- 依可視區間動態調整 Y 軸範圍、MA5 與動能標記，並隱藏未來或視窗外的圖形。
- 補齊深色與淺色主題、ARIA 說明、鍵盤焦點、減少動作偏好及行動版操作樣式。

### 修正

- 修正分類軸自動略過刻度時，後半段 K 棒外框與費用標籤錯置到圖表左側的問題。
- 忽略未來時間戳的 Token，避免提前納入累積量、費用與趨勢線。
- 將自訂圖形裁切在圖表範圍內，避免覆蓋座標軸與控制項。

## [0.2.2] - 2026-07-14

### 新增

- 在工作階段重建抽屜加入估算費用，沿用每日工作階段資料的 `cost_usd`，使列表與明細顯示一致。
- 新增專案專用的版本升級與正式發佈技能，涵蓋版本同步、零警告驗證、標籤、GitHub Actions 與 Release 資產檢查。

### 變更

- 統一從表格列與 Token 圖表開啟工作階段抽屜的資料傳遞方式，改為傳入完整 Session 物件。
- 桌面版工作階段統計區擴充為七欄，並調整 900px 與 480px 以下的響應式排列。

### 修正

- 修正 `scripts/get.sh` 透過管線解析最新版號時，因 `grep -m1` 提前關閉管線而間歇觸發 `curl: (23)` 的問題。
- 最新版號改由 GitHub `/releases/latest` 的最終重新導向網址取得，並檢查未發生重新導向的邊界情況。

## [0.2.1] - 2026-07-12

### 修正

- 修正 Antigravity 與 GitHub Copilot CLI 共用同步 SQL 寫入 26 個欄位、卻只有 25 個 `VALUES` 佔位符，導致 SQLite 拒絕整批資料的問題。
- 補齊 Antigravity 完整同步路徑回歸測試，驗證 `source_kind`、`tokens_cache_write` 與 `delta_cache_write` 等欄位可正確保存。
- 將 README、`scripts/get.sh` 與 `scripts/get.ps1` 的 GitHub Raw 來源分支修正為 `main`。

## [0.2.0] - 2026-07-12

### 新增

- 新增 VS Code 工作區儲存資料與 GitHub Copilot Chat 工作階段解析器。
- 解析工作階段、對話要求、模型、Token 用量、工具呼叫與時間軸內容，並重播 VS Code 操作紀錄以處理更新及刪除。
- 加入來源識別與來源範圍唯一索引，讓 Copilot CLI 與 VS Code Copilot Chat 可在相同助理類型下分來源同步，避免互相覆蓋或重複。
- 將新來源整合進每日明細、工作階段時間軸、CLI 匯出與匯入流程。
- 新增解析、重播、資料保存及既有 Copilot 資料來源遷移測試。

### 變更

- 將 Linux、macOS 與 Windows 的一行安裝命令改為 README 的主要上手方式。
- 統一前端中英文顯示名稱為 GitHub Copilot。

## [0.1.5] - 2026-07-11

### 修正

- 將匯入 API 的請求內容上限提高至 200 MiB，避免大型 JSON 被 Axum 預設限制拒絕。
- 修正每日匯入 SQL 的欄位、佔位符與參數數量不一致問題。
- 強化匯入交易與錯誤處理，避免部分寫入造成資料不一致。
- 在 `Cargo.toml` 設定預設執行目標並調整 Makefile，使 `make run` 在多執行檔專案中仍會啟動儀表板伺服器。

### 測試

- 新增大型請求與匯入資料寫入的回歸測試。

## [0.1.4] - 2026-07-11

### 新增

- 新增 `scripts/get.sh`，可偵測 Linux 或 macOS 的平台與 CPU 架構，下載指定或最新 Release 後執行安裝。
- 新增 `scripts/get.ps1`，提供對應的 Windows 一行安裝流程。
- 新增 `scripts/build.ps1`，在 Windows 執行 release 測試與全部 targets 建置。

### 變更

- 改善執行檔資源定位，確保從 Release 套件安裝後仍可讀取前端與定價資產。
- 將 Rust 編譯警告視為建置失敗，涵蓋儀表板與 CLI 兩個 binary targets。
- Release workflow 新增安裝腳本語法檢查、實際安裝、服務啟動與 API 煙霧測試。

## [0.1.3] - 2026-07-11

### 新增

- 新增每日使用量 JSON 匯出與匯入 API。
- 新增 `token-usage-insights-cli`，支援依助理與日期匯出、匯入資料。
- 加入匯入來源識別、重複資料排除及延伸 Codex 欄位保存。
- 在 Web 介面加入匯出、匯入操作與結果提示。

### 變更

- 將語言切換按鈕改為台灣與美國國旗圖示，並記錄素材來源。

### 修正

- 修正 `token-usage-insights-cli` 共用主程式模組時的路徑解析，恢復兩個 binary targets 的正常編譯。

## [0.1.2] - 2026-07-10

### 新增

- 新增 PowerShell Status Line，以及 Antigravity 與 GitHub Copilot 的 Windows 啟動腳本。
- 重整 `install.ps1`，提供 Windows 原生安裝流程。
- 新增 Windows 測試腳本，並在 GitHub Actions Release workflow 執行 Windows 測試與安裝煙霧測試。
- 新增跨平台 Release 資源定位模組，使執行檔可找到 `static/` 與 `pricing.csv`。

### 修正

- 改善 Windows 環境變數、使用者目錄、路徑分隔符與執行檔資源定位。
- 修正 Codex 工作階段重建、增量 Token 計算、重複事件與累積計數重設處理。
- 改善前端載入、錯誤顯示與跨平台路徑處理。

## [0.1.1] - 2026-07-10

### 新增

- 新增 Cursor 助理類型、本機日誌解析、API、時間軸、工作階段清單與前端篩選介面。
- 新增 Cursor 圖示與中英文介面文字。
- 擴充 Cursor 的 GPT-5、Claude Sonnet、Haiku、Opus 與 Fable 系列模型定價。
- 新增 GPT-5.6 模型 ID 與定價資料。

### 變更

- 將助理選擇器調整為單行顯示。
- 加入跨平台換行正規化設定，並更新 repository URL、專案歸屬與畫面截圖來源。

### 修正

- Codex 工作階段日誌缺少 `model` 欄位時，不再套用可能造成錯誤費用估算的預設模型。

## [0.1.0] - 2026-07-07

### 新增

- 建立 Axum、SQLite 與靜態前端組成的統一儀表板，同步 Antigravity、GitHub Copilot CLI、Codex CLI 與 Claude Code 的本機使用紀錄。
- 提供每日、每月與年度彙整，以及圖表、明細表、專案與模型統計。
- 顯示輸入、輸出、快取讀取、快取寫入與推理 Token，並依 `pricing.csv` 估算費用及處理 272K context 定價門檻。
- 重建 Codex 與 Antigravity 對話時間軸，解析工具呼叫、推理能力、壓縮事件、Git 分支及儲存庫資訊。
- 從 Codex 與 Antigravity 對話內容產生工作階段名稱。
- 提供 Codex 額度限制、手動重置查詢、憑證清單、憑證切換與過期檢查。
- 提供 Linux systemd user service、Antigravity 與 Copilot Status Line、Makefile、安裝腳本及 tag 驅動的跨平台 GitHub Release workflow。
- 建立正體中文與英文介面、行動版側邊欄、偏好保存與圖表導覽。

### 變更

- 將統一資料庫預設位置改為 `~/.token-usage-insights`，並提供舊資料庫自動遷移。
- 將後端拆分為 handlers、資料庫、定價與時間軸模組，前端拆分語系與樣式資源。
- 將 API 讀取路徑上的同步改為每 5 秒執行的背景增量同步。

### 修正

- 修正硬編碼的個人家目錄路徑、Codex 設定語系及跨平台資源路徑。
- 修正 Codex 與 Antigravity 時間軸解析、Codex Token 增量計算及 Antigravity Git 資訊顯示。
- 修正行動版側邊欄遮擋、黑畫面、標題擠壓、圖表導覽索引與年度版面問題。
- 修正並補齊多個 Gemini、Claude、GPT 與 GPT-OSS 模型的定價規則。

[未發行]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.38...HEAD
[10.0.38]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.37...v10.0.38
[10.0.37]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.36...v10.0.37
[10.0.36]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.35...v10.0.36
[10.0.35]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.34...v10.0.35
[10.0.34]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.33...v10.0.34
[10.0.33]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.32...v10.0.33
[10.0.32]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.31...v10.0.32
[10.0.31]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.30...v10.0.31
[10.0.30]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.29...v10.0.30
[10.0.29]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.28...v10.0.29
[10.0.28]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.27...v10.0.28
[10.0.27]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.26...v10.0.27
[10.0.26]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.25...v10.0.26
[10.0.21]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.20...v10.0.21
[10.0.20]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.19...v10.0.20
[10.0.19]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.18...v10.0.19
[10.0.18]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.17...v10.0.18
[10.0.17]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.16...v10.0.17
[10.0.16]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.15...v10.0.16
[10.0.15]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.14...v10.0.15
[10.0.14]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.13...v10.0.14
[10.0.13]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.12...v10.0.13
[10.0.12]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.11...v10.0.12
[10.0.11]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.10...v10.0.11
[10.0.10]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.9...v10.0.10
[10.0.9]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.8...v10.0.9
[10.0.8]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.7...v10.0.8
[10.0.7]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.6...v10.0.7
[10.0.6]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.5...v10.0.6
[10.0.5]: https://github.com/fun-ed/TokenUsageInsights/compare/v10.0.4...v10.0.5
[10.0.4]: https://github.com/fun-ed/TokenUsageInsights/compare/v1.0.0...v10.0.4
[1.0.0]: https://github.com/fun-ed/TokenUsageInsights/compare/v0.9.9...v1.0.0
[0.9.9]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.9.8...v0.9.9
[0.9.8]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.9.5...v0.9.8
[0.9.5]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.9.4...v0.9.5
[0.9.4]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.9.3...v0.9.4
[0.9.3]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.9.2...v0.9.3
[0.9.2]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.8.3...v0.9.0
[0.8.3]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.8.2...v0.8.3
[0.8.2]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.8.1...v0.8.2
[0.8.1]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.7.5...v0.8.0
[0.6.1]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.3.2...v0.4.0
[0.3.2]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.1.5...v0.2.0
[0.1.5]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/doggy8088/TokenUsageInsights/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/doggy8088/TokenUsageInsights/releases/tag/v0.1.0
