//! Source diagnostics and transactional local usage resets.

use crate::config::{absolute_root, Harness, SourceConfig};
use crate::db;
use rusqlite::{params_from_iter, Connection, OpenFlags, TransactionBehavior};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

const SUPPORTED_ASSISTANTS: [&str; 12] = [
    "antigravity",
    "copilot",
    "vscode",
    "codex",
    "claude",
    "cursor",
    "grok",
    "pi",
    "omp",
    "muse",
    "mcode",
    "devin",
];

fn configured_roots(config: &SourceConfig, assistant: &str) -> Vec<PathBuf> {
    let roots = match assistant {
        "antigravity" => [Harness::Antigravity, Harness::AntigravityApp]
            .into_iter()
            .flat_map(|harness| config.roots(harness))
            .collect(),
        "copilot" => {
            let mut roots = config.roots(Harness::Copilot);
            roots.extend(config.roots(Harness::CopilotApp));
            roots.extend(crate::vscode::workspace_storage_roots(
                config.additional(Harness::Vscode),
            ));
            roots
        }
        "vscode" => {
            let mut roots =
                crate::vscode::workspace_storage_roots(config.additional(Harness::Vscode));
            roots.extend(
                roots
                    .clone()
                    .into_iter()
                    .filter_map(|path| Some(path.parent()?.parent()?.to_path_buf())),
            );
            // SDK transcripts and their registry live under Copilot roots.
            roots.extend(config.roots(Harness::Copilot));
            roots
        }
        "codex" => config.roots(Harness::Codex),
        "claude" => db::claude_sources_with(config.additional(Harness::Claude))
            .into_iter()
            .map(|source| source.dir)
            .collect(),
        "cursor" => config.roots(Harness::Cursor),
        "grok" => config.roots(Harness::Grok),
        "pi" => config.roots(Harness::Pi),
        "omp" => db::omp_sources_with(config.additional(Harness::Omp))
            .into_iter()
            .map(|source| source.dir)
            .collect(),
        "muse" => config.roots(Harness::Muse),
        "mcode" => config.roots(Harness::Mcode),
        "devin" => config.roots(Harness::Devin),
        _ => Vec::new(),
    };
    crate::config::deduplicate_roots(roots)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ResetMode {
    Cache,
    Rows,
    All,
}

impl ResetMode {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "cache" => Some(Self::Cache),
            "rows" => Some(Self::Rows),
            "all" => Some(Self::All),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Cache => "cache",
            Self::Rows => "rows",
            Self::All => "all",
        }
    }

    pub(crate) fn deletes_rows(self) -> bool {
        self != Self::Cache
    }
}

#[derive(Debug)]
pub(crate) struct ResetScope {
    pub(crate) assistants: Option<Vec<String>>,
    pub(crate) source_dir: Option<PathBuf>,
}

impl ResetScope {
    fn includes(&self, assistant: &str) -> bool {
        self.assistants
            .as_ref()
            .is_none_or(|list| list.iter().any(|name| name == assistant))
    }
}

#[derive(Debug, Default)]
pub(crate) struct ResetReport {
    pub(crate) usage_rows_before: i64,
    pub(crate) usage_rows_after: i64,
    pub(crate) usage_rows_deleted: i64,
    pub(crate) import_rows_kept: i64,
    pub(crate) import_rows_deleted: i64,
    pub(crate) cursor_keys_deleted: usize,
    pub(crate) cursor_keys_kept_hook: usize,
    pub(crate) cursor_keys_kept_migration: usize,
    pub(crate) source_dirs_deleted: usize,
    pub(crate) import_batches_deleted: usize,
}

// Copilot uses this column for native row identity as well as for JSON imports.
const IMPORTED: &str = "(import_batch_id IS NOT NULL OR (import_source_id IS NOT NULL AND NOT (
    (assistant_type IN ('copilot', 'vscode') AND source_kind = 'copilot-cli'
        AND import_source_id GLOB 'copilot-cli-agents:*') OR
    (assistant_type = 'copilot' AND source_kind = 'copilot-app'
        AND import_source_id GLOB 'copilot-app:*'))))";

fn assistant_filter(scope: &ResetScope) -> (Vec<String>, Vec<String>) {
    match &scope.assistants {
        Some(assistants) => (
            vec![format!(
                "assistant_type IN ({})",
                vec!["?"; assistants.len()].join(", ")
            )],
            assistants.clone(),
        ),
        None => (vec!["1".into()], Vec::new()),
    }
}

pub(crate) fn source_dir_is_registered(conn: &Connection, dir: &Path) -> Result<bool, String> {
    let target = absolute_root(dir);
    Ok(db::list_usage_source_directories(conn)?
        .iter()
        .any(|(_, _, _, registered)| absolute_root(registered) == target))
}

fn cursor_owners(key: &str) -> &[&str] {
    let prefix = key.split(':').next().unwrap_or_default();
    match prefix {
        "antigravity" | "antigravity_app" => &["antigravity"],
        "copilot-cli-transcript" => &["copilot", "vscode"],
        "copilot" | "copilot-app-transcript" | "vscode" => &["copilot"],
        "sync" if key.starts_with("sync:copilot_cli_agents:") => &["copilot", "vscode"],
        "sync"
            if key.starts_with("sync:copilot_app:")
                || key.starts_with("sync:copilot_app_transcript:") =>
        {
            &["copilot"]
        }
        "cursor" | "cursor-agent-kv" | "cursor-composer-data" => &["cursor"],
        "codex" => &["codex"],
        "claude" | "claude-default" | "claude-profile" | "claude-source" => &["claude"],
        "grok" => &["grok"],
        "pi" => &["pi"],
        "omp" | "omp-profile" | "omp-source" => &["omp"],
        "muse" => &["muse"],
        "mcode" => &["mcode"],
        "devin" => &["devin"],
        _ => &[],
    }
}

fn is_hook_cursor(key: &str) -> bool {
    let prefix = key.split(':').next().unwrap_or_default();
    if !matches!(prefix, "antigravity" | "copilot") {
        return false;
    }
    let file = key.rsplit(['/', ':']).next().unwrap_or_default();
    file.strip_prefix("usage-")
        .and_then(|part| part.strip_suffix(".jsonl"))
        .is_some()
}

fn cursor_matches_directory(
    key: &str,
    dir: &Path,
    dir_keys: &BTreeSet<String>,
    profiles: &[String],
) -> bool {
    let (prefix, rest) = key.split_once(':').unwrap_or((key, ""));
    // Absolute-path cursors are shared across roots for Codex and VS Code Chat.
    let path = Path::new(rest);
    if matches!(prefix, "codex" | "vscode")
        && path.is_absolute()
        && absolute_root(path).starts_with(dir)
    {
        return true;
    }
    let root_key = match prefix {
        "copilot-cli-transcript" | "copilot-app-transcript" | "claude-source" => {
            rest.split(':').next()
        }
        "omp-profile" | "omp-source" => rest.split(':').find(|part| dir_keys.contains(*part)),
        "cursor-agent-kv" | "cursor-composer-data" => rest.split(':').nth(1),
        "sync" => rest
            .strip_prefix("copilot_app:cursor:")
            .or_else(|| rest.strip_prefix("copilot_cli_agents:"))
            .and_then(|tail| tail.split(':').next()),
        _ => rest
            .strip_prefix("source:")
            .and_then(|tail| tail.split(':').next()),
    };
    if root_key.is_some_and(|key| dir_keys.contains(key)) {
        return true;
    }
    if profiles.iter().any(|profile| {
        key.strip_prefix(profile)
            .is_some_and(|tail| tail.starts_with(':'))
    }) {
        return true;
    }
    // Legacy default cursors have a relative path with no encoded source key.
    let harness = match prefix {
        "antigravity" => Harness::Antigravity,
        "antigravity_app" => Harness::AntigravityApp,
        "copilot" => Harness::Copilot,
        "cursor" => Harness::Cursor,
        "grok" => Harness::Grok,
        "pi" => Harness::Pi,
        "omp" => Harness::Omp,
        "muse" => Harness::Muse,
        "mcode" => Harness::Mcode,
        _ => return false,
    };
    key.split_once(':')
        .is_some_and(|(_, rest)| !rest.starts_with("source:"))
        && harness
            .primary_root()
            .is_some_and(|root| absolute_root(&root) == dir)
}

pub(crate) fn reset_cached_usage(
    conn: &mut Connection,
    mode: ResetMode,
    scope: &ResetScope,
    dry_run: bool,
) -> Result<ResetReport, String> {
    if scope.source_dir.is_some() && mode != ResetMode::Rows {
        return Err("--source-dir 只能搭配 --mode rows".into());
    }
    let tx = conn
        .transaction_with_behavior(if dry_run {
            TransactionBehavior::Deferred
        } else {
            TransactionBehavior::Immediate
        })
        .map_err(|err| err.to_string())?;

    let (agent_conditions, agent_values) = assistant_filter(scope);
    let mut row_conditions = agent_conditions.clone();
    let mut row_values = agent_values.clone();
    let mut dir_conditions = agent_conditions.clone();
    let mut dir_values = agent_values.clone();
    let directory = scope.source_dir.as_deref().map(absolute_root);
    let mut cursor_dir_keys = BTreeSet::new();
    let mut cursor_profiles = Vec::new();
    if let Some(dir) = &directory {
        let dir_key = db::additional_source_key(dir);
        cursor_dir_keys.insert(dir_key.clone());
        if scope.includes("cursor") {
            let ledger = absolute_root(&dir.join("state.vscdb"));
            let key = db::hash_fnv1a_64(&ledger.to_string_lossy().replace('\\', "/"));
            cursor_dir_keys.insert(format!("{key:016x}"));
        }
        let mut registered = false;
        let mut registered_paths = BTreeSet::from([dir_key.clone()]);
        for (assistant, kind, key, root) in db::list_usage_source_directories(&tx)? {
            let selected = scope.includes(&assistant)
                || (assistant == "copilot" && kind == "copilot-cli" && scope.includes("vscode"));
            if selected && absolute_root(&root) == *dir {
                registered = true;
                cursor_dir_keys.insert(key);
                registered_paths.insert(db::additional_source_key(&root));
            }
        }
        if scope.assistants.is_none() && !registered {
            return Err("找不到已登錄的來源目錄，請同時指定 --agent".into());
        }
        for source in db::get_claude_sources() {
            if absolute_root(&source.dir) == *dir {
                cursor_profiles.push(source.source_kind);
            }
        }

        let root = dir.to_string_lossy().into_owned();
        let prefix = if root.ends_with('/') {
            root.clone()
        } else {
            format!("{root}/")
        };
        let path_params = vec!["?"; registered_paths.len()].join(", ");
        let registry_match = format!("EXISTS (SELECT 1 FROM usage_source_directories AS dirs
            WHERE (dirs.assistant_type = usage_entries.assistant_type OR
                (usage_entries.assistant_type = 'vscode' AND usage_entries.source_kind = 'copilot-cli'
                 AND dirs.assistant_type = 'copilot'))
            AND dirs.source_kind = usage_entries.source_kind
            AND dirs.source_dir_key = usage_entries.source_dir_key AND lower(hex(dirs.dir_path)) IN ({path_params}))");
        row_conditions.push(format!("({registry_match} OR source_dir_key = ? OR
            (source_dir_key IS NULL AND (transcript_path = ? OR substr(transcript_path, 1, length(?)) = ?)))"));
        row_values.extend(registered_paths.iter().cloned());
        row_values.extend([dir_key, root, prefix.clone(), prefix]);
        dir_conditions.push(format!("lower(hex(dir_path)) IN ({path_params})"));
        dir_values.extend(registered_paths);
    }
    let row_filter = row_conditions.join(" AND ");
    let native_filter = format!("{row_filter} AND NOT {IMPORTED}");
    let delete_filter = if mode == ResetMode::Rows {
        &native_filter
    } else {
        &row_filter
    };
    let count = |sql: &str, values: &[String]| -> Result<i64, String> {
        tx.query_row(sql, params_from_iter(values), |row| row.get(0))
            .map_err(|err| err.to_string())
    };
    let usage_rows_before = count(
        &format!("SELECT COUNT(*) FROM usage_entries WHERE {row_filter}"),
        &row_values,
    )?;
    let import_rows_before = count(
        &format!("SELECT COUNT(*) FROM usage_entries WHERE {row_filter} AND {IMPORTED}"),
        &row_values,
    )?;
    let mut report = ResetReport {
        usage_rows_before,
        usage_rows_deleted: if mode.deletes_rows() {
            count(
                &format!("SELECT COUNT(*) FROM usage_entries WHERE {delete_filter}"),
                &row_values,
            )?
        } else {
            0
        },
        import_rows_deleted: if mode == ResetMode::All {
            import_rows_before
        } else {
            0
        },
        ..ResetReport::default()
    };
    report.usage_rows_after = usage_rows_before - report.usage_rows_deleted;
    report.import_rows_kept = import_rows_before - report.import_rows_deleted;

    let cursor_keys = {
        let mut stmt = tx
            .prepare("SELECT filename FROM sync_state")
            .map_err(|err| err.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|err| err.to_string())?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|err| err.to_string())?
    };
    for key in cursor_keys {
        if key.starts_with("migration:") {
            report.cursor_keys_kept_migration += 1;
            continue;
        }
        // Pending markers trigger retries even when the original transcript disappeared.
        if key.starts_with(db::VSCODE_AGENT_HOST_OWNER_PREFIX)
            || key.starts_with("sync:copilot_cli_agents:pending:")
            || key.starts_with("sync:copilot_app_transcript:pending:")
            || (scope.assistants.is_some()
                && !cursor_owners(&key)
                    .iter()
                    .any(|owner| scope.includes(owner)))
            || directory.as_ref().is_some_and(|dir| {
                !cursor_matches_directory(&key, dir, &cursor_dir_keys, &cursor_profiles)
            })
        {
            continue;
        }
        if is_hook_cursor(&key) && mode == ResetMode::Cache {
            report.cursor_keys_kept_hook += 1;
            continue;
        }
        if !dry_run {
            tx.execute("DELETE FROM sync_state WHERE filename = ?", [&key])
                .map_err(|err| err.to_string())?;
        }
        report.cursor_keys_deleted += 1;
    }

    if mode.deletes_rows() {
        if !dry_run {
            // Catalogs can be offline. Preserve the per-root SDK attribution when
            // deleting the usage rows that normally carry it across a re-scan.
            tx.execute(&format!("INSERT OR IGNORE INTO sync_state (filename, last_synced_size, last_synced_time)
                SELECT DISTINCT '{}' || source_dir_key || ':' || COALESCE(parent_session_id, session_id), 0, 0
                FROM usage_entries WHERE {delete_filter} AND assistant_type = 'vscode'
                AND source_kind = 'copilot-cli' AND source_dir_key IS NOT NULL AND NOT {IMPORTED}",
                db::VSCODE_AGENT_HOST_OWNER_PREFIX), params_from_iter(&row_values)).map_err(|err| err.to_string())?;
            tx.execute(
                &format!("DELETE FROM usage_entries WHERE {delete_filter}"),
                params_from_iter(&row_values),
            )
            .map_err(|err| err.to_string())?;
        }
        // Keep registrations needed by surviving rows, including imported records.
        if mode == ResetMode::Rows {
            dir_conditions.push(format!(
                "NOT EXISTS (SELECT 1 FROM usage_entries WHERE
                usage_entries.assistant_type = usage_source_directories.assistant_type
                AND usage_entries.source_kind = usage_source_directories.source_kind
                AND usage_entries.source_dir_key = usage_source_directories.source_dir_key
                AND {IMPORTED})"
            ));
        }
        let filter = dir_conditions.join(" AND ");
        report.source_dirs_deleted = count(
            &format!("SELECT COUNT(*) FROM usage_source_directories WHERE {filter}"),
            &dir_values,
        )? as usize;
        if !dry_run {
            tx.execute(
                &format!("DELETE FROM usage_source_directories WHERE {filter}"),
                params_from_iter(&dir_values),
            )
            .map_err(|err| err.to_string())?;
        }
    }
    if mode == ResetMode::All {
        let filter = agent_conditions.join(" AND ");
        report.import_batches_deleted = count(
            &format!("SELECT COUNT(*) FROM import_batches WHERE {filter}"),
            &agent_values,
        )? as usize;
        if !dry_run {
            tx.execute(
                &format!("DELETE FROM import_batches WHERE {filter}"),
                params_from_iter(&agent_values),
            )
            .map_err(|err| err.to_string())?;
        }
    }
    tx.commit().map_err(|err| err.to_string())?;
    Ok(report)
}

pub(crate) fn open_reset_db() -> Result<Connection, String> {
    let path = db::get_insights_dir().join("token_usage_insights.db");
    let exists = path.try_exists().map_err(|err| err.to_string())?;
    let conn = Connection::open(&path).map_err(|err| err.to_string())?;
    conn.busy_timeout(std::time::Duration::from_secs(15))
        .map_err(|err| err.to_string())?;
    if !exists {
        db::init_db(&conn)?;
    }
    Ok(conn)
}

pub(crate) fn open_readonly_db() -> Result<Connection, String> {
    let path = db::get_insights_dir().join("token_usage_insights.db");
    match path.try_exists() {
        Ok(false) => {
            let conn = Connection::open_in_memory().map_err(|err| err.to_string())?;
            db::init_db(&conn)?;
            Ok(conn)
        }
        Ok(true) => {
            let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(|err| err.to_string())?;
            conn.busy_timeout(std::time::Duration::from_secs(15))
                .map_err(|err| err.to_string())?;
            Ok(conn)
        }
        Err(err) => Err(err.to_string()),
    }
}

/// Shared by the dashboard and real resets; its inode must survive releases.
pub(crate) fn lock_runtime() -> Result<std::fs::File, String> {
    let dir = db::get_insights_dir();
    std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(".runtime.lock"))
        .map_err(|err| err.to_string())?;
    if !crate::updater::try_lock_file_exclusive(&lock).map_err(|err| err.to_string())? {
        return Err("看板或重置指令正在使用資料庫".into());
    }
    Ok(lock)
}

#[derive(Debug)]
pub(crate) struct SourceUsageRow {
    pub(crate) assistant: String,
    pub(crate) source_kind: String,
    /// 給使用者看的根目錄字串；未登錄 key 時是佔位說明而不是路徑。
    pub(crate) label: String,
    pub(crate) rows: usize,
    pub(crate) sessions: usize,
    pub(crate) exists: bool,
    pub(crate) configured: bool,
    pub(crate) registered: bool,
}

#[derive(Debug)]
pub(crate) struct UnconfiguredBucket {
    pub(crate) assistant: String,
    pub(crate) rows: usize,
    /// 逐字稿所在目錄與筆數，依筆數由多到少排序。
    pub(crate) dirs: Vec<(PathBuf, usize)>,
}

#[derive(Default)]
struct Bucket {
    rows: usize,
    sessions: BTreeSet<(String, String)>,
    root: Option<PathBuf>,
    configured: bool,
    registered: bool,
}

fn match_configured_root<'a>(transcript: &Path, roots: &'a [PathBuf]) -> Option<&'a Path> {
    roots
        .iter()
        .filter(|root| transcript.starts_with(root))
        .max_by_key(|root| root.components().count())
        .map(|root| root.as_path())
}

fn transcript_parent(transcript: &str) -> PathBuf {
    Path::new(transcript)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

fn record_unconfigured(
    unconfigured: &mut BTreeMap<String, (usize, BTreeMap<PathBuf, usize>)>,
    assistant: &str,
    parent: PathBuf,
) {
    let entry = unconfigured.entry(assistant.to_string()).or_default();
    entry.0 += 1;
    *entry.1.entry(parent).or_insert(0) += 1;
}

/// 列出目前資料庫內的來源分佈。
///
/// 逐筆串流 `usage_entries` 並在 Rust 端聚合，而不是用 SQL `LIKE` 比對路徑：
/// `LIKE` 會把路徑內的 `%` / `_` 當成萬用字元，且 `Path::starts_with` 天然以
/// 路徑元件為邊界（`/a/b` 不會匹配 `/a/bc`）。
pub(crate) fn list_sources(
    conn: &Connection,
    assistants: Option<&[String]>,
) -> Result<(Vec<SourceUsageRow>, Vec<UnconfiguredBucket>), String> {
    let config = SourceConfig::load()?;
    let scope: Vec<&str> = match assistants {
        Some(list) => SUPPORTED_ASSISTANTS
            .iter()
            .copied()
            .filter(|name| list.iter().any(|value| value == name))
            .collect(),
        None => SUPPORTED_ASSISTANTS.to_vec(),
    };

    let configured_roots: BTreeMap<_, _> = scope
        .iter()
        .map(|assistant| (*assistant, configured_roots(&config, assistant)))
        .collect();

    // 已登錄的 source_dir_key → 實際目錄。
    let mut registry: HashMap<(String, String, String), PathBuf> = HashMap::new();
    for (assistant, kind, key, dir) in db::list_usage_source_directories(conn)? {
        registry.insert((assistant, kind, key), dir);
    }

    let mut buckets: BTreeMap<(String, String, String), Bucket> = BTreeMap::new();
    let mut unconfigured: BTreeMap<String, (usize, BTreeMap<PathBuf, usize>)> = BTreeMap::new();
    // 已出現過的 (assistant, 根目錄字串)，避免為同一個根目錄再補一列 0 筆的列。
    let mut seen_roots: BTreeSet<(String, String)> = BTreeSet::new();

    {
        let mut stmt = conn
            .prepare(
                "SELECT assistant_type, source_kind, source_dir_key, session_id,
                        COALESCE(parent_session_id, ''), transcript_path
                 FROM usage_entries",
            )
            .map_err(|error| format!("讀取使用量來源失敗: {error}"))?;
        let mut rows = stmt
            .query([])
            .map_err(|error| format!("讀取使用量來源失敗: {error}"))?;
        while let Some(row) = rows
            .next()
            .map_err(|error| format!("讀取使用量來源失敗: {error}"))?
        {
            let assistant: String = row.get(0).map_err(|error| error.to_string())?;
            if !scope.iter().any(|name| *name == assistant) {
                continue;
            }
            let source_kind: String = row.get(1).map_err(|error| error.to_string())?;
            let dir_key: Option<String> = row.get(2).map_err(|error| error.to_string())?;
            let session_id: String = row.get(3).map_err(|error| error.to_string())?;
            let parent_session_id: String = row.get(4).map_err(|error| error.to_string())?;
            let transcript: Option<String> = row.get(5).map_err(|error| error.to_string())?;
            let roots = configured_roots
                .get(assistant.as_str())
                .map(Vec::as_slice)
                .unwrap_or_default();

            // 這一列屬於哪個顯示 bucket；`None` 代表落在「未設定路徑」。
            let placement = match &dir_key {
                Some(key) => {
                    let registered = registry
                        .get(&(assistant.clone(), source_kind.clone(), key.clone()))
                        .or_else(|| {
                            (assistant == "vscode" && source_kind == "copilot-cli")
                                .then(|| {
                                    registry.get(&(
                                        "copilot".into(),
                                        source_kind.clone(),
                                        key.clone(),
                                    ))
                                })
                                .flatten()
                        });
                    let configured_key = roots
                        .iter()
                        .find(|root| db::additional_source_key(root) == *key);
                    match registered.or(configured_key) {
                        Some(dir) => {
                            let normalized = absolute_root(dir);
                            let configured = roots.contains(&normalized);
                            let label = normalized.to_string_lossy().into_owned();
                            seen_roots.insert((assistant.clone(), label.clone()));
                            Some((label, Some(normalized), configured, registered.is_some()))
                        }
                        None => Some((format!("(未登錄 key: {key})"), None, false, false)),
                    }
                }
                None => match transcript.as_deref() {
                    Some(transcript) => match match_configured_root(Path::new(transcript), roots) {
                        Some(root) => {
                            let label = root.to_string_lossy().to_string();
                            seen_roots.insert((assistant.clone(), label.clone()));
                            Some((label, Some(root.to_path_buf()), true, false))
                        }
                        None => {
                            record_unconfigured(
                                &mut unconfigured,
                                &assistant,
                                transcript_parent(transcript),
                            );
                            None
                        }
                    },
                    None => {
                        record_unconfigured(&mut unconfigured, &assistant, PathBuf::new());
                        None
                    }
                },
            };

            let Some((label, root, configured, registered)) = placement else {
                continue;
            };
            let bucket = buckets.entry((assistant, source_kind, label)).or_default();
            bucket.rows += 1;
            bucket.sessions.insert((session_id, parent_session_id));
            bucket.root = root;
            bucket.configured |= configured;
            bucket.registered |= registered;
        }
    }

    // 已設定但完全沒有資料的根目錄也要列出來：使用者剛換路徑時，
    // 這是確認「新路徑有沒有被讀到」最快的方法。
    for (assistant, roots) in &configured_roots {
        for root in roots {
            let label = root.to_string_lossy().to_string();
            if seen_roots.contains(&((*assistant).to_string(), label.clone())) {
                continue;
            }
            let bucket = buckets
                .entry(((*assistant).to_string(), "-".to_string(), label))
                .or_default();
            bucket.root = Some(root.clone());
            bucket.configured = true;
        }
    }

    let rows = buckets
        .into_iter()
        .map(|((assistant, source_kind, label), bucket)| SourceUsageRow {
            assistant,
            source_kind,
            label,
            rows: bucket.rows,
            sessions: bucket.sessions.len(),
            exists: bucket
                .root
                .as_ref()
                .map(|root| root.exists())
                .unwrap_or(false),
            configured: bucket.configured,
            registered: bucket.registered,
        })
        .collect();

    let unconfigured = unconfigured
        .into_iter()
        .map(|(assistant, (rows, dirs))| {
            let mut dirs: Vec<(PathBuf, usize)> = dirs.into_iter().collect();
            dirs.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
            UnconfiguredBucket {
                assistant,
                rows,
                dirs,
            }
        })
        .collect();

    Ok((rows, unconfigured))
}

/// 目前是否有看板服務在跑（讀 `<INSIGHTS_DIR>/.server.pid`）。
pub(crate) fn running_server_pid() -> Option<u32> {
    running_server_pid_at(&db::get_insights_dir().join(".server.pid"))
}

fn running_server_pid_at(path: &Path) -> Option<u32> {
    let raw = std::fs::read_to_string(path).ok()?;
    let pid = raw.trim().parse::<u32>().ok()?;
    crate::updater::is_process_alive(pid).then_some(pid)
}
