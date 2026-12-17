# Token 战情室

Token 战情室是本地优先的 AI Coding Agent 用量看板。它将本地记录导入 SQLite，显示 Token、预估费用与 Session 时间轴。

支持 Antigravity、Copilot、Codex、Claude Code、Cursor、Grok Build、Pi、OMP、Muse Code 和 MiniMax Code；所有来源均保持本地读取。

本仓库是 `fun-ed` fork，功能以 [docs/fork-spec.md](docs/fork-spec.md) 为准，不以 upstream 为准。仅支持 macOS 与 Linux，没有 CI/CD，发布一律手动。英文 [README](README.md) 是正式说明。

Claude Code 会读取 `~/.claude` 与每个含 `projects/` 的 `~/.claude-profiles/<name>/`，Web UI 以 `Default`、`work`、`p2` 等 badge 标示来源。要后台自动导入，请用 release 内的 `scripts/install.sh --service` 安装服务。Claude Code 默认 30 天删除 transcript，请在各 profile 的 `settings.json` 设置 `"cleanupPeriodDays": 365`。

OMP 同时读取 `~/.omp/agent/sessions` 与 `~/.omp/profiles/<name>/agent/sessions`，保留各 profile 的独立来源。设置 `OMP_DIR` 时停用自动 profile 发现。

Antigravity CLI 与桌面 App 均支持原生会话。看板默认读取 `~/.gemini/antigravity-cli/brain/` 与 `~/.gemini/antigravity/brain/` 的原生会话记录，并只读查询 `conversations/<session-id>.db` 获取每次回复的模型。旧版 `usage/` 收集文件仍可导入，同一会话不会重复计算。费用为依 `pricing.csv` 的预估；模型或价格不明时无法预估，不代表免费。

若 SQLite 报告 `search_documents_fts` 索引损坏，请先停止服务并备份整个 `search-index` 目录，再按[搜索索引重建步骤](README.md#rebuild-the-transcript-search-index)修复。重启后，请用至少三个字符的已知短语验证全文搜索。

当前版本为 [v10.0.38](https://github.com/fun-ed/TokenUsageInsights/releases/tag/v10.0.38)。每日趋势图可查看各会话的预估费用，并新增 GPT-6.3 Astra 费率。完整功能与安装方式见[英文 README](README.md)。

v10.0.25 新增的可选整合页可只读显示 Magpie、CodeBurn 和用户选择的 ccusage daily JSON；三者都不导入、不去重，也不会与既有报告或彼此相加。Magpie 未定价用量不会显示为 US$0；CodeBurn 只支持 `daily-cache.v74.json`，并标示来源时区与 cache metadata；ccusage 不会自动执行，只有用户选择 JSON 导出后才在当前页面解析。完整限制见[可选整合说明](docs/optional-integrations.md)。

v10.0.24 选择性同步 upstream v1.5.1 的 GPT-6.1 Terra 定价。Global 每百万 Token 输入／缓存读取／输出在 272K 以下为 US$1.00／0.05／5.00，超过为 US$2.00／0.10／7.50；Cursor 使用 US$1.00／0.05／5.00。费用为预估，既有优惠期限及限制见[官方价格核查](docs/research/2026-10-21-prompt-cache-pricing.md)。完整 macOS 安装命令见英文 README。

要集中分析多个 `CODEX_HOME` 或云盘同步的其他电脑记录，可在 `config.yaml` 加入 `additional_sources`（例如 `codex: ['~/Cloud Drive/laptop/.codex']`）。额外目录会追加到默认来源与 profile 之后，启动、后台同步与「立即同步」都会重新读取设置；额外的 Claude Code 与 OMP 目录各自成为独立来源。完整说明见英文 [README](README.md#additional-sources-multiple-homes-and-computers)。

侧栏 **总览** 合并所有 Agent、Claude 与 OMP profile，按总 Token 排名 Harness，显示 Token 与费用占比，并按 Agent 堆叠每日用量：

![总览月报：Harness 排名与各 Agent 堆叠图](screenshots/dashboard-all-monthly.png)

OMP 与 Claude Code 的单一 Agent 月报：

![OMP 月报](screenshots/dashboard-omp-monthly.png)

![Claude Code 月报](screenshots/dashboard-claude-monthly.png)

```bash
git clone https://github.com/fun-ed/TokenUsageInsights.git
cd TokenUsageInsights
cargo run --release
```

在浏览器打开 <http://localhost:3003>。

要仅构建并安装本机 CLI，执行 `make install-local`。完整看板资源与后台服务请使用 release 的安装脚本；本次发布提供 Apple Silicon 与 Intel macOS 软件包，不包含 Linux 二进制或 npm Registry 发布。
