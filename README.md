# Token War Room

Token War Room is a local-first dashboard for AI coding-agent usage. It imports local usage records into SQLite and shows token counts, estimated costs, and session timelines.

This repository is the `fun-ed` fork. Its behavior is defined by [docs/fork-spec.md](docs/fork-spec.md), not by the upstream project. It supports macOS and Linux only and has no CI/CD; releases are built and uploaded manually.

English is the canonical README. Short translations are available in [繁體中文](README.zh-TW.md) and [简体中文](README.zh-CN.md).

## Screenshots

The sidebar **Overview** (總覽) combines every agent, including all Claude Code and OMP profiles. It ranks harnesses by total tokens, shows token and cost shares, and stacks daily usage by agent:

![Overview monthly report with harness ranking and per-agent stacked chart](screenshots/dashboard-all-monthly.png)

Single-agent monthly reports for OMP and Claude Code:

![OMP monthly report](screenshots/dashboard-omp-monthly.png)

![Claude Code monthly report](screenshots/dashboard-claude-monthly.png)

## Install a precompiled CLI on macOS

The [v10.0.38 release](https://github.com/fun-ed/TokenUsageInsights/releases/tag/v10.0.38) provides CLI packages for Apple Silicon (`aarch64-apple-darwin`) and Intel (`x86_64-apple-darwin`) Macs. No Rust toolchain is needed.

For a quick local install from this fork's latest release (not the upstream repository), run:

```bash
curl -fsSL https://raw.githubusercontent.com/fun-ed/TokenUsageInsights/main/scripts/get.sh | bash && "$HOME/.local/bin/token-usage-insights"
```

The installer selects the matching macOS CLI, copies the dashboard into `~/.local/share/token-usage-insights`, and links the executable at `~/.local/bin/token-usage-insights`. Open <http://localhost:3003> if the browser does not open automatically.

To verify the checksum before installing, download the release package manually (set `target=x86_64-apple-darwin` on an Intel Mac):

```bash
version=v10.0.38
target=aarch64-apple-darwin
archive="token-usage-insights-${version}-${target}.tar.gz"
mkdir -p "$HOME/Downloads/token-usage-insights"
cd "$HOME/Downloads/token-usage-insights"
curl -fLO "https://github.com/fun-ed/TokenUsageInsights/releases/download/${version}/${archive}"
curl -fLO "https://github.com/fun-ed/TokenUsageInsights/releases/download/${version}/SHA256SUMS"
grep -F "  ${archive}" SHA256SUMS | shasum -a 256 -c -
tar -xzf "$archive"
bash "token-usage-insights-${version}-${target}/scripts/install.sh"
"$HOME/.local/bin/token-usage-insights" --version
"$HOME/.local/bin/token-usage-insights"
```

To invoke the CLI by name from zsh, add `export PATH="$HOME/.local/bin:$PATH"` to `~/.zshrc` and start a new terminal. Run the quick installer again to upgrade. Both architectures are also available as [Apple Silicon DMG](https://github.com/fun-ed/TokenUsageInsights/releases/download/v10.0.38/token-usage-insights-v10.0.38-aarch64-apple-darwin.dmg) and [Intel DMG](https://github.com/fun-ed/TokenUsageInsights/releases/download/v10.0.38/token-usage-insights-v10.0.38-x86_64-apple-darwin.dmg). For Linux, build from source unless a matching Linux asset is listed in the release.

## Import automatically in the background

The dashboard imports new records while the server is running. To keep it running after login, install it as a user service from an extracted release package:

```bash
bash "token-usage-insights-${version}-${target}/scripts/install.sh" --service
```

On macOS this installs the launchd agent `com.tokenusageinsights`; on Linux it installs a systemd user service. The service listens on `0.0.0.0:3003` by default, which exposes the dashboard to your local network. Set `HOST=127.0.0.1` before the command to keep it local. Do not run `install.sh` from inside the install directory.

## Run from source

```bash
git clone https://github.com/fun-ed/TokenUsageInsights.git
cd TokenUsageInsights
cargo run --release
```

Open <http://localhost:3003>.

### v10.0.38 changes

The daily trend chart shows estimated session costs and rescales when you hide total tokens. GPT-6.3 Astra pricing includes standard and Batch API rates, long-context rates above 272,000 input tokens, and a Cursor estimate.

### v10.0.37 changes

`reset --source-dir` exits with status 1 when the directory is unregistered and matches no usage rows.

### v10.0.36 changes

Use `sources` to inspect usage by source root and `reset` to rebuild sync cursors. The startup log lists configured extra roots and flags missing or duplicate paths. See [source diagnostics and reset](#source-diagnostics-and-reset).

Define local model rates or aliases using [`pricing.models`](#custom-model-pricing). The dashboard uses these rules for cost estimates as soon as you save `config.yaml`.

Cargo and npm package versions are synchronized at `10.0.36`. This release publishes macOS packages and keeps the existing dependency versions.

### v10.0.35 changes

VS Code Agent has its own dashboard view for locally launched VS Code Agent Host sessions backed by the Copilot SDK. The dashboard reuses the existing usage and transcripts, so the overview counts each call once.

Use `⌘K` or `Ctrl+K` to search local conversation history by agent, date, or content type. Search results link to the matching message. The search API accepts loopback connections only. The transcript index lives in an owner-only `search-index` directory under the Insights data directory.

Antigravity imports native sessions from both the CLI and the desktop App. The dashboard labels each source separately. The App defaults to `~/.gemini/antigravity` and can be configured with `ANTIGRAVITY_APP_DIR`.

OMP estimates apply models.dev v1 long-context tiers based on input plus cache-read tokens.

The dashboard includes Devin CLI imports, session details, prompt search, and all-agent reporting from its local SQLite database. Imports keep per-call model and effort metadata, deduplicate saved snapshots, and separate sources that share a session ID. No Devin cloud API call is required.

Published Devin prices cover SWE 1.6/1.7, SWE 2 Lightning, and Muse Wonder 1.0. SWE 2 and SWE 2 Flash have no numeric USD rate in the CLI catalog, so their unpriced calls are excluded from cost estimates. This does not mean those calls were free. Claude Fable 5.2 standard, Fast, and Batch rates are also included.

Remote transfers run only when explicitly requested:

```bash
token-usage-insights export-all --out "$AZURE_BLOB_SAS_URL"
token-usage-insights import --url "$USAGE_JSON_HTTPS_URL"
```

Exports contain usage records, including session names and paths. Share them only with trusted recipients. Use a short-lived, least-privilege SAS token; URLs passed as arguments can be visible in the process list even though the CLI does not print their signatures.

For separate imported-data dashboards from a source checkout, see [optional Docker support](https://github.com/fun-ed/TokenUsageInsights/blob/v10.0.38/docker/README.md). To compare packaged prices with official documents manually, run `mise exec -- node scripts/pricing-check.mjs`. The check only reports differences; it does not modify prices or create issues.

## What it reads

The dashboard reads local data from Antigravity, Copilot, Codex, Claude Code, Cursor, Grok Build, Pi, OMP, Muse Code, MiniMax Code, and Devin CLI. It supports macOS and Linux.

### Antigravity CLI

Antigravity CLI needs no Status Line or collector script. The dashboard reads native session transcripts from `~/.gemini/antigravity-cli/brain/<session-id>/.system_generated/logs/transcript_full.jsonl` and resolves each response's model read-only from `conversations/<session-id>.db`. Costs are estimates from `pricing.csv`; an unknown model or price means the cost cannot be estimated, not that it was free. Older `usage/usage-YYYY-MM-DD.jsonl` collector files are still imported, and native rows replace hook rows for the same session without double counting. When copying history to another computer, keep both `brain/` and `conversations/`.

### Claude Code profiles

Claude Code usage is read from `~/.claude` and from every `~/.claude-profiles/<name>/` directory that contains `projects/`. New profiles are picked up on the next sync. The dashboard labels each session with its source: `Default` or the profile name, such as `work` or `p2`. Setting `CLAUDE_DIR` reads only that directory and skips profile discovery.

Only transcripts that still exist can be imported. Claude Code deletes transcripts after 30 days by default, so set `"cleanupPeriodDays": 365` in each profile's `settings.json`.

### OMP profiles

OMP usage is read from source root `~/.omp` (sessions at `~/.omp/agent/sessions`) and every source root `~/.omp/profiles/<name>/` (sessions at `agent/sessions`). Profiles are rediscovered on each sync, so newly created profiles are imported automatically. Setting `OMP_DIR` reads only that configured OMP root and disables profile discovery.

The default source keeps the backward-compatible `source_kind` `omp-session`; profiles use `omp-profile:<name>`, and [additional OMP roots](#additional-sources-multiple-homes-and-computers) use `omp-source:<hex path>`. Each source retains independent database identity. Token usage (including per-turn `usage.cost`) comes from session JSONL files, not binary blobs or SQLite usage extraction.

### Devin CLI

By default, Devin CLI usage is read from `~/.local/share/devin/cli/sessions.db`; `XDG_DATA_HOME` changes the base directory, while `DEVIN_DIR` overrides the source root. The reader opens the `sessions` and `message_nodes` tables read-only. It uses local per-call usage and per-call model and effort metadata, deduplicates requests/messages within each source, and keeps source identities separate. It makes no cloud API calls and does not infer cost from source USD or ACU values. Models without a known price remain unpriced.

### Additional sources: multiple homes and computers

Add `additional_sources` to `config.yaml` to scan extra data roots for any tool, such as a second `CODEX_HOME` or folders that a cloud drive syncs from other computers:

```yaml
additional_sources:
  codex: ['~/work-codex', '~/Cloud Drive/laptop/.codex']
  claude: ['~/Cloud Drive/laptop/.claude']
  omp: ['~/Cloud Drive/laptop/.omp']
  copilot: ['~/Cloud Drive/laptop/.copilot']
  devin: ['~/Cloud Drive/laptop/.local/share/devin/cli']
```

- Keys: `antigravity`, `copilot`, `copilot_app`, `vscode`, `codex`, `claude`, `cursor`, `grok`, `pi`, `omp`, `muse`, `mcode`, `devin`. Each path is a tool root with its usual layout: `antigravity` → `brain/` and `conversations/` (legacy `usage/` also works); `codex` → `sessions/` and `archived_sessions/`; `claude`, `cursor` → `projects/`; `pi`, `omp` → `agent/sessions/`; `grok`, `muse`, `mcode` → `sessions/`; `devin` → `sessions.db`; `vscode` → a VS Code user data root containing `User/workspaceStorage/`.
- Extra roots **extend** the default sources, Claude Code profiles, and OMP profiles. `*_DIR` variables still choose the primary root.
- Each extra Claude Code or OMP root is a separate source. The dashboard labels its sessions with the last two path components, for example `laptop/.claude`.
- Paths accept absolute paths, `~`, and `$HOME`. Relative paths resolve against the config file's directory. Repeated paths and symlinks to the same directory are scanned once; missing directories are skipped until they appear.
- Startup, background sync, and **Sync Now** reload the file, so no restart is needed. Removing a source keeps the usage already imported.
- The first existing `config.yaml` wins: the insights directory (`INSIGHTS_DIR` if set), `~/.token-usage-insights/`, then the working directory. Invalid YAML makes sync fail with the file path instead of silently using defaults.

### Source diagnostics and reset

Use `sources` after changing a source path. It shows which roots are configured or registered, whether they exist, and how much usage is associated with them. Add `--verbose` for directory details.

```sh
token-usage-insights sources --agent codex --verbose
token-usage-insights reset --agent codex --dry-run
token-usage-insights reset --agent codex
```

The default `cache` mode clears eligible sync cursors and syncs again while preserving usage rows. `--no-sync` defers the sync. Stop the dashboard before applying a reset. Pass `--dry-run` first to preview its effect.

`--mode rows` removes collected usage and keeps imported records and batches. It can target one root with `--source-dir <path>`. `--mode all` also removes imports in the selected agent scope. Both modes require `--yes` when applied. Back up the SQLite database before either deletion mode if you need to keep usage whose source files are gone.

Moving the same Antigravity or Copilot transcripts to a different root can count their usage twice because both roots are tracked separately. Use `sources --verbose` to find the old root and preview its cleanup with `reset --agent <name> --mode rows --source-dir <old-root> --dry-run`. An unregistered path with no matching usage exits with status 1.

### Rebuild the transcript search index

If SQLite reports `malformed inverted index for FTS5 table main.search_documents_fts`, rebuild the full-text index from the existing `search_documents` rows. This keeps the original transcripts and usage database intact. It cannot recover missing documents.

1. Check the server's `INSIGHTS_DIR` (default `~/.token-usage-insights`) and available space for a backup and temporary writes. Use SQLite 3.42 or later with FTS5 and the trigram tokenizer.
2. Stop all dashboard processes using this directory. For a packaged user service, use the stop command below. Wait for the process to exit and release the database.
3. Back up the entire `search-index` directory, including any `-wal` and `-shm` files, to a private location. Verify the copy before running SQL. The backup contains conversation text.

| Service | Stop | Start |
| --- | --- | --- |
| macOS launchd | `launchctl bootout "gui/$(id -u)/com.tokenusageinsights"` | `launchctl bootstrap "gui/$(id -u)" "$HOME/Library/LaunchAgents/com.tokenusageinsights.plist"` |
| Linux systemd | `systemctl --user stop token-usage-insights.service` | `systemctl --user start token-usage-insights.service` |

Run these checks in Bash with the same data directory as the server. Stop if any check fails.

```bash
db="${INSIGHTS_DIR:-$HOME/.token-usage-insights}/search-index/transcripts.db"
(
  set -e
  test -f "$db" && test ! -L "$db" && test ! -L "${db%/*}" || exit 1
  command -v lsof >/dev/null
  if lsof "$db"; then exit 1; fi
  backup=$(mktemp -d "$HOME/search-index-backup.XXXXXXXX")
  cp -Rp "${db%/*}" "$backup/search-index"
  diff -qr "${db%/*}" "$backup/search-index"
  printf 'Verified backup in %s\n' "$backup"
)
```

After verifying the backup, run the repair while the service remains stopped.

```bash
sqlite3 -bail "$db" <<'SQL'
SELECT count(*) FROM search_documents;
SELECT count(*) FROM search_indexed_files;
PRAGMA secure_delete=ON;
BEGIN IMMEDIATE;
INSERT INTO search_documents_fts(search_documents_fts) VALUES('rebuild');
INSERT INTO search_documents_fts(search_documents_fts,rank) VALUES('integrity-check',1);
COMMIT;
SELECT count(*) FROM search_documents;
SELECT count(*) FROM search_indexed_files;
PRAGMA quick_check;
SQL
```

Both counts must stay unchanged and `quick_check` must return `ok`. The `rank=1` check compares the index with the document text. If a check fails, keep the server stopped, move the failed directory aside and restore the entire backup with owner-only directory permissions (`0700`). Never mix SQLite sidecar files from different copies.

Start the server again. Use `⌘K` or `Ctrl+K` to search for a known phrase of at least three characters. Shorter searches bypass FTS5. The loopback endpoint `/api/all/search?q=example` searches user prompts by default.

### Custom model pricing

Set `pricing.models` in `config.yaml`. Rates are in USD per million tokens. Explicit rates require `input` and `output`, and `cache_input` defaults to zero. A string aliases an existing model and inherits its pricing rules.

```yaml
pricing:
  models:
    local-coder:
      input: 0.20
      cache_input: 0.02
      output: 0.80
    internal-terra: gpt-6.2-terra
```

The **Pricing** table shows configured rates and aliases. Saving the file updates estimates on the next read, including historical usage. Estimated rates and source-reported costs retain their existing precedence for each agent.

### Privacy and pricing

It does not send usage logs to AI providers. Prices are estimates. When a source does not report a cost, the dashboard uses a matching local pricing rule. The server refreshes its models.dev price cache when available.

v10.0.25 adds opt-in, source-local views for Magpie Gateway, CodeBurn, and user-selected ccusage daily JSON. Magpie distinguishes unpriced usage from US$0. CodeBurn reads only the supported `daily-cache.v74.json` and labels its cache timezone and freshness metadata. ccusage is never run automatically; it is parsed only after the user selects a JSON export. These sources are not imported, deduplicated, or added to TokenUsageInsights or each other. See [optional integrations](docs/optional-integrations.md).

v10.0.24 selectively ports upstream v1.5.1's GPT-6.1 Terra pricing. Global input/cache-read/output rates per million tokens are USD 1.00/0.05/5.00 for prompts up to 272K tokens and USD 2.00/0.10/7.50 above that threshold. Cursor uses USD 1.00/0.05/5.00. Existing models.dev precedence, daily model breakdowns, profiles, and all-agent reports are preserved. No database, API, CLI, or environment changes are required.

v10.0.23 selectively ports upstream v1.5.0's daily model breakdown. Daily reports now show model rankings, session counts, tokens, and estimated costs, with expandable session details. The daily usage API adds `models`, and model session queries accept `YYYY-MM-DD` alongside months and years. All-agent reports and profile source identities remain supported. No database migration or environment changes are required; upstream CI and Windows changes are excluded.

v10.0.22 selectively ports upstream v1.4.1. Copilot CLI now reconciles event-file and SQLite usage per call, preserving actual UTC timestamps for resumed sessions and intraday charts. The first sync repairs available history automatically without clearing the database; incomplete or ambiguous sources retain existing usage and retry. Manual imports, other source roots, subagents, and captured thinking effort remain isolated. Ollama `muse-spark-open` and `muse-spark-open:cloud` use USD 1.25/0.15/4.25 per million input/cache-read/output tokens.

v10.0.21 updates Gemini 4 Argon to its introductory standard rates (USD 2/0.10/10 per million input/cache-read/output tokens through November 30, 2026), adds MiniMax M3.1-Flash and Claude Fable/Mythos 5.1, and updates DeepSeek Flash aliases for V4.1-Flash-1017. DeepSeek estimates use peak rates, not off-peak billing. Prices are current snapshots, not historical billing rules; see the [official-source pricing review](docs/research/2026-10-21-prompt-cache-pricing.md) for expiry dates and the unresolved DeepSeek Pro routing discrepancy.

v10.0.20 hides `<pasted_content ...>` wrappers in session titles while keeping their contents. Titles starting with `<system-reminder>` display as `Magpie` when the working directory contains `magpie`. These are display-only changes; source logs, harness attribution, and token totals are unchanged.

v10.0.19 selectively ports the non-Windows changes from upstream v1.3.2. Background sync processes the newest files first, stops within the current file transaction on shutdown, and the dashboard refreshes itself while the startup sync advances. Antigravity CLI usage is imported from native session logs without a Status Line collector, and native sessions recover their working directory.

Since v10.0.18 (upstream v1.2.1), Claude Code reads each response's `usage.speed`; Fast Mode adds `-fast` to the stored model and pricing ID. Bundled Opus 5.5 prices are USD 4/0.20/20 per million input/cache-read/output tokens, or 8/0.40/40 for Fast Mode, without the old 200K context tier. Sonnet 5.5 uses 2/0.10/10, and Sonnet 5 uses 2/0.20/10. Historical records without transcripts remain unchanged because their speed cannot be recovered. Windows-specific changes and CI workflows are excluded.


On Daily, `manifest/auto` sessions default to 0 USD. Select `glm-5.3`, `deepseek-v4.1-flash`, or `glm-5.3-flash` in the session's estimated-cost model selector to save a pricing choice in SQLite and refresh the costs. The choice applies only to that source and session across all dates, survives synchronization and restarts, and leaves the original model display and source logs unchanged. Select the 0 USD default to clear it. The Overview remains read-only.

## Development

```bash
make fmt
make check
make test
make test-scripts   # install.sh systemd unit tests (no systemd needed)
```

To build and install the CLI locally, run `make install-local`. It installs only the executable into `~/.local/bin`; it does not copy dashboard assets or restart a service. Use the release installer for a complete dashboard installation.
