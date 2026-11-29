use std::process::Command;

#[test]
fn help_and_invalid_commands_exit_without_initializing_the_server() {
    let missing_dir = std::env::temp_dir().join(format!(
        "insights-help-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    for command in [
        None,
        Some("export"),
        Some("export-all"),
        Some("import"),
        Some("update"),
        Some("sources"),
        Some("reset"),
    ] {
        for flag in ["--help", "-h"] {
            let mut process = Command::new(env!("CARGO_BIN_EXE_token-usage-insights"));
            process
                .env("INSIGHTS_DIR", &missing_dir)
                .env("HOST", "invalid-host");
            if let Some(command) = command {
                process.arg(command);
            }
            let result = process.arg(flag).output().unwrap();
            assert!(result.status.success(), "{:?}", result);
            let help = String::from_utf8(result.stdout).unwrap();
            assert!(help.starts_with(concat!("Token 戰情室 v", env!("CARGO_PKG_VERSION"))));
            assert!(help.contains("token-usage-insights"));
            if command.is_none() {
                for expected in [
                    "設定檔 (config.yaml)",
                    "additional_sources:",
                    "pricing:",
                    "vscode / devin",
                    "config.yml 的檔案不會被讀取",
                ] {
                    assert!(help.contains(expected), "help is missing {expected}");
                }
            }
            assert!(!help.contains("token-usage-insights-cli"));
            assert!(!missing_dir.exists());
        }
    }
    for args in [
        vec!["unknown"],
        vec!["--unknown"],
        vec!["export"],
        vec!["import"],
        vec!["export-all", "--out"],
        vec!["update", "--unknown"],
        vec!["update", "-v", "-f"],
        vec!["update", "--target-version", "--check"],
        vec!["reset"],
        vec!["reset", "--agent", "devin", "--mode", "rows"],
        vec!["reset", "--agent", "devin", "--source-dir", "/fixture"],
        vec!["sources", "--agent", "--verbose"],
        vec!["sources", "--agent", "devin", "--all-agents"],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_token-usage-insights"))
            .env("INSIGHTS_DIR", &missing_dir)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(!missing_dir.exists());
    }
}

#[test]
fn remote_cli_urls_require_safe_https_before_network_or_database_access() {
    let missing_dir = std::env::temp_dir().join(format!(
        "insights-import-url-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    for url in [
        "http://example.invalid/usage.json?sig=private-token",
        "https://user:private-token@example.invalid/usage.json?sig=private-token",
        "https://example.invalid/usage.json?sig=private-token#fragment",
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_token-usage-insights"))
            .env("INSIGHTS_DIR", &missing_dir)
            .args(["import", "--url", url])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2));
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(!stderr.contains("private-token"));
        assert!(!missing_dir.exists());
    }
    let result = Command::new(env!("CARGO_BIN_EXE_token-usage-insights"))
        .env("INSIGHTS_DIR", &missing_dir)
        .args([
            "export-all",
            "--out",
            "http://example.invalid/container?sig=private-token",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&result.stderr).contains("private-token"));
    assert!(!missing_dir.exists());
    let result = Command::new(env!("CARGO_BIN_EXE_token-usage-insights"))
        .env("INSIGHTS_DIR", &missing_dir)
        .args([
            "import",
            "--file",
            "usage.json",
            "--url",
            "https://example.invalid/usage.json?sig=private-token",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&result.stderr).contains("private-token"));
    assert!(!missing_dir.exists());
}

#[test]
fn update_safety_rejection_in_source_checkout_creates_isolated_log() {
    let missing_dir = std::env::temp_dir().join(format!(
        "insights-update-safety-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));

    // In a git repository checkout, `update`, `--update`, and `-u` should be rejected by safety check (exit code 2)
    for cmd in ["update", "--update", "-u"] {
        let result = Command::new(env!("CARGO_BIN_EXE_token-usage-insights"))
            .env_remove("npm_config_user_agent")
            .env_remove("npm_lifecycle_event")
            .env_remove("npm_package_json")
            .env("INSIGHTS_DIR", &missing_dir)
            .arg(cmd)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2));
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            stderr.contains("開發目錄")
                || stderr.contains("非標準安裝目錄")
                || stderr.contains("npm")
        );
    }
    assert!(missing_dir.join("update.log").exists());
    let _ = std::fs::remove_dir_all(&missing_dir);
}

#[test]
fn source_maintenance_preserves_scopes_imports_and_read_only_preview() {
    use rusqlite::{params, Connection};
    use std::os::fd::AsRawFd;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Fixture(std::path::PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let fixture = Fixture(std::env::temp_dir().join(format!(
        "insights-source-maintenance-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    )));
    std::fs::create_dir(&fixture.0).unwrap();
    let insights = fixture.0.join("insights");
    let claude = fixture.0.join(".claude-profiles/work");
    let omp = fixture.0.join(".omp/profiles/personal");
    let devin = fixture.0.join("devin_%");
    let other_devin = fixture.0.join("devin_%_other");
    for root in [
        claude.join("projects"),
        omp.join("agent/sessions"),
        devin.clone(),
        other_devin.clone(),
    ] {
        std::fs::create_dir_all(root).unwrap();
    }
    let command = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_token-usage-insights"))
            .current_dir(&fixture.0)
            .env_clear()
            .env("HOME", &fixture.0)
            .env("INSIGHTS_DIR", &insights)
            .env("DEVIN_DIR", &devin)
            .args(args)
            .output()
            .unwrap()
    };
    let success = |args: &[&str]| {
        let result = command(args);
        assert!(result.status.success(), "{args:?}: {result:?}");
        String::from_utf8(result.stdout).unwrap()
    };

    success(&["sources", "--agent", "devin-cli"]);
    success(&[
        "reset",
        "--agent",
        "devin-cli",
        "--mode",
        "all",
        "--dry-run",
    ]);
    assert!(
        !insights.exists(),
        "read-only commands created an insights directory"
    );
    success(&["reset", "--agent", "devin", "--no-sync"]);
    let db_path = insights.join("token_usage_insights.db");
    let conn = Connection::open(&db_path).unwrap();
    let devin_key = devin
        .canonicalize()
        .unwrap()
        .as_os_str()
        .as_encoded_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    for (assistant, kind, session, path, key, import, batch) in [
        (
            "devin",
            "devin-cli",
            "local",
            devin.join("sessions.db"),
            Some(devin_key.as_str()),
            None,
            None,
        ),
        (
            "devin",
            "devin-cli",
            "backup",
            devin.join("sessions.db"),
            Some(devin_key.as_str()),
            Some("backup-1"),
            Some("batch-1"),
        ),
        (
            "devin",
            "devin-cli",
            "neighbor",
            other_devin.join("sessions.db"),
            None,
            None,
            None,
        ),
        (
            "claude",
            "claude-profile:work",
            "claude",
            claude.join("projects/test.jsonl"),
            None,
            None,
            None,
        ),
        (
            "omp",
            "omp-profile:personal",
            "omp",
            omp.join("agent/sessions/test.jsonl"),
            None,
            None,
            None,
        ),
        (
            "vscode",
            "copilot-cli",
            "sdk",
            fixture.0.join("events.jsonl"),
            Some("sdk-root"),
            Some("copilot-cli-agents:sdk-root:sdk:call:hash"),
            None,
        ),
        (
            "copilot",
            "vscode-chat",
            "chat",
            fixture.0.join("chat.jsonl"),
            None,
            None,
            None,
        ),
    ] {
        conn.execute("INSERT INTO usage_entries
            (assistant_type, source_kind, session_id, transcript_path, source_dir_key, import_source_id, import_batch_id, timestamp, date, turn_no)
            VALUES (?, ?, ?, ?, ?, ?, ?, '2026-01-01T00:00:00Z', '2026-01-01', 1)",
            params![assistant, kind, session, path.to_str(), key, import, batch]).unwrap();
    }
    conn.execute("INSERT INTO import_batches (id, assistant_type, import_date, total_records, imported_records, skipped_duplicates, created_at)
        VALUES ('batch-1', 'devin', '2026-01-01', 1, 1, 0, 0)", []).unwrap();
    conn.execute(
        "INSERT INTO usage_source_directories VALUES ('devin', 'devin-cli', ?1, ?2)",
        params![
            devin_key,
            devin.canonicalize().unwrap().as_os_str().as_encoded_bytes()
        ],
    )
    .unwrap();
    let devin_cursor = format!("devin:source:{devin_key}:database");
    for cursor in [
        "migration:antigravity_user_request_names",
        "antigravity:usage-2026-01-01.jsonl",
        "antigravity_app:brain/sdk/transcript.jsonl",
        "claude-profile:work:projects/test.jsonl",
        "omp-profile:personal:key:agent/sessions/test.jsonl",
        "vscode:/test/chat.jsonl",
        "copilot-cli-transcript:sdk-root:sdk",
        "sync:copilot_cli_agents:sdk-root::2026-01-01T00:00:00::1",
        "sync:copilot_app:cursor:sdk-root::2026-01-01T00:00:00::1",
        &devin_cursor,
        "devin:source:other:database",
    ] {
        conn.execute(
            "INSERT OR REPLACE INTO sync_state VALUES (?, 1, 0)",
            [cursor],
        )
        .unwrap();
    }

    let row_exists = |session: &str| {
        conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM usage_entries WHERE session_id = ?)",
            [session],
            |row| row.get::<_, bool>(0),
        )
        .unwrap()
    };
    let cursor_exists = |key: &str| {
        conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sync_state WHERE filename = ?)",
            [key],
            |row| row.get::<_, bool>(0),
        )
        .unwrap()
    };
    let sources = success(&[
        "sources",
        "--agent",
        "claude-code",
        "--agent",
        "oh-my-pi",
        "--agent",
        "devin-cli",
        "--agent",
        "vscode",
    ]);
    for expected in [
        "claude-profile:work",
        "omp-profile:personal",
        "devin-cli",
        "sdk-root",
    ] {
        assert!(sources.contains(expected), "{sources}");
    }

    let runtime_lock = std::fs::File::open(insights.join(".runtime.lock")).unwrap();
    assert_eq!(
        unsafe { libc::flock(runtime_lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
        0
    );
    let before = std::fs::read(&db_path).unwrap();
    let preview = success(&[
        "reset",
        "--agent",
        "devin-cli",
        "--mode",
        "all",
        "--dry-run",
    ]);
    assert!(preview.contains("保留 0 筆，刪除 1 筆"), "{preview}");
    assert_eq!(before, std::fs::read(&db_path).unwrap());
    assert_eq!(
        command(&["reset", "--agent", "devin", "--no-sync"])
            .status
            .code(),
        Some(1)
    );
    drop(runtime_lock);

    success(&[
        "reset",
        "--agent",
        "devin",
        "--mode",
        "rows",
        "--source-dir",
        devin.to_str().unwrap(),
        "--yes",
        "--no-sync",
    ]);
    assert!(!row_exists("local"));
    assert!(row_exists("backup"));
    assert!(row_exists("neighbor"));
    assert!(!cursor_exists(&devin_cursor));
    assert!(cursor_exists("devin:source:other:database"));
    assert_eq!(
        conn.query_row("SELECT COUNT(*) FROM usage_source_directories", [], |row| {
            row.get::<_, i64>(0)
        })
        .unwrap(),
        1
    );
    assert_eq!(
        conn.query_row("SELECT COUNT(*) FROM import_batches", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        1
    );

    success(&[
        "reset",
        "--agent",
        "claude-code",
        "--agent",
        "oh-my-pi",
        "--agent",
        "antigravity",
        "--no-sync",
    ]);
    assert!(row_exists("claude") && row_exists("omp"));
    assert!(!cursor_exists("claude-profile:work:projects/test.jsonl"));
    assert!(!cursor_exists(
        "omp-profile:personal:key:agent/sessions/test.jsonl"
    ));
    assert!(!cursor_exists("antigravity_app:brain/sdk/transcript.jsonl"));
    assert!(cursor_exists("migration:antigravity_user_request_names"));
    assert!(cursor_exists("antigravity:usage-2026-01-01.jsonl"));

    success(&[
        "reset",
        "--agent",
        "vscode",
        "--mode",
        "rows",
        "--yes",
        "--no-sync",
    ]);
    assert!(!row_exists("sdk"));
    assert!(row_exists("chat"));
    assert!(!cursor_exists("copilot-cli-transcript:sdk-root:sdk"));
    assert!(!cursor_exists(
        "sync:copilot_cli_agents:sdk-root::2026-01-01T00:00:00::1"
    ));
    assert!(cursor_exists("vscode-agent-host-owner:sdk-root:sdk"));
    assert!(cursor_exists("vscode:/test/chat.jsonl"));
    assert!(cursor_exists(
        "sync:copilot_app:cursor:sdk-root::2026-01-01T00:00:00::1"
    ));

    success(&[
        "reset",
        "--agent",
        "devin",
        "--mode",
        "all",
        "--yes",
        "--no-sync",
    ]);
    assert!(!row_exists("backup") && !row_exists("neighbor"));
    assert_eq!(
        conn.query_row("SELECT COUNT(*) FROM import_batches", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert!(row_exists("chat"));
}
