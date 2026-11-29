use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

/// Keys deliberately match dashboard assistant identifiers, with separate
/// entries for the collectors that split one assistant across two data roots:
/// Copilot CLI/App share a home, while Antigravity CLI/App use distinct homes.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Harness {
    Antigravity,
    AntigravityApp,
    Copilot,
    CopilotApp,
    Vscode,
    Codex,
    Claude,
    Cursor,
    Grok,
    Pi,
    Omp,
    Muse,
    Mcode,
    Devin,
}

impl Harness {
    fn config_key(self) -> &'static str {
        match self {
            Self::Antigravity => "antigravity",
            Self::AntigravityApp => "antigravity_app",
            Self::Copilot => "copilot",
            Self::CopilotApp => "copilot_app",
            Self::Vscode => "vscode",
            Self::Codex => "codex",
            Self::Claude => "claude",
            Self::Cursor => "cursor",
            Self::Grok => "grok",
            Self::Pi => "pi",
            Self::Omp => "omp",
            Self::Muse => "muse",
            Self::Mcode => "mcode",
            Self::Devin => "devin",
        }
    }

    pub(crate) fn primary_root(self) -> Option<PathBuf> {
        use crate::db;
        Some(match self {
            Self::Antigravity => db::get_antigravity_dir(),
            Self::AntigravityApp => crate::paths::antigravity_app_dir(),
            Self::Copilot => db::get_copilot_dir(),
            Self::CopilotApp => crate::paths::copilot_app_dir(),
            Self::Vscode => return None, // VS Code discovers multiple platform defaults.
            Self::Codex => db::get_codex_dir(),
            Self::Claude => db::get_claude_dir(),
            Self::Cursor => db::get_cursor_dir(),
            Self::Grok => db::get_grok_dir(),
            Self::Pi => db::get_pi_dir(),
            Self::Omp => db::get_omp_dir(),
            Self::Muse => db::get_muse_dir(),
            Self::Mcode => db::get_mcode_dir(),
            Self::Devin => db::get_devin_dir(),
        })
    }
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct SourceConfig {
    #[serde(default)]
    additional_sources: BTreeMap<Harness, Vec<PathBuf>>,
}

/// Keep the existing config search order shared with the updater. The first
/// existing file wins; a malformed or unreadable file must not silently select
/// a different set of source directories from a fallback file.
pub(crate) fn read_config_file() -> Result<Option<(PathBuf, String)>, String> {
    let mut candidates = vec![crate::db::get_insights_dir().join("config.yaml")];
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join(".token-usage-insights/config.yaml"));
    }
    candidates.push(PathBuf::from("config.yaml"));
    for path in candidates {
        match std::fs::read_to_string(&path) {
            Ok(content) => return Ok(Some((path, content))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("無法讀取 {}: {error}", path.display())),
        }
    }
    Ok(None)
}

impl SourceConfig {
    pub(crate) fn load() -> Result<Self, String> {
        match read_config_file()? {
            Some((path, content)) => Self::parse(&content, &path),
            None => Ok(Self::default()),
        }
    }

    fn parse(content: &str, config_path: &Path) -> Result<Self, String> {
        let mut config: Self = serde_yaml_ng::from_str(content)
            .map_err(|error| format!("{} 設定格式錯誤: {error}", config_path.display()))?;
        let base = config_path.parent().unwrap_or_else(|| Path::new("."));
        for (harness, paths) in &mut config.additional_sources {
            for path in paths {
                if path.as_os_str().to_string_lossy().trim().is_empty() {
                    return Err(format!(
                        "{} 的 additional_sources.{harness:?} 不可包含空白路徑",
                        config_path.display()
                    ));
                }
                *path = crate::paths::expand_common_prefix(path.clone());
                if path.is_relative() {
                    *path = base.join(&path);
                }
                *path = absolute_root(path);
            }
        }
        Ok(config)
    }

    pub(crate) fn startup_report() -> Option<String> {
        let (path, content) = read_config_file().ok()??;
        let config = Self::parse(&content, &path).ok()?;
        config.additional_sources_report(&path)
    }

    fn additional_sources_report(&self, config_path: &Path) -> Option<String> {
        let total: usize = self.additional_sources.values().map(Vec::len).sum();
        if total == 0 {
            return None;
        }

        let mut lines = vec![format!(
            "📁 已載入 additional_sources（{total} 個路徑，設定檔：{}）",
            config_path.display()
        )];
        for (&harness, paths) in &self.additional_sources {
            if paths.is_empty() {
                continue;
            }
            let roots = self.roots(harness);
            let mut seen = harness
                .primary_root()
                .map(|path| absolute_root(&path))
                .into_iter()
                .collect::<HashSet<_>>();
            match harness {
                Harness::Claude => seen.extend(
                    crate::db::claude_sources_with(&[])
                        .iter()
                        .map(|source| absolute_root(&source.dir)),
                ),
                Harness::Omp => seen.extend(
                    crate::db::omp_sources_with(&[])
                        .iter()
                        .map(|source| absolute_root(&source.dir)),
                ),
                Harness::Vscode => seen.extend(crate::vscode::workspace_storage_roots(&[])),
                _ => {}
            }
            for path in paths {
                let identity = if harness == Harness::Vscode {
                    absolute_root(&path.join("User/workspaceStorage"))
                } else {
                    path.clone()
                };
                let note = if !seen.insert(identity) || !roots.contains(path) {
                    "（與其他來源重複，已略過）"
                } else if !path.is_dir() {
                    "（目前找不到目錄）"
                } else {
                    ""
                };
                lines.push(format!(
                    "   • {}：{}{note}",
                    harness.config_key(),
                    path.display()
                ));
            }
        }
        Some(lines.join("\n"))
    }

    pub(crate) fn roots(&self, harness: Harness) -> Vec<PathBuf> {
        if matches!(harness, Harness::Antigravity | Harness::AntigravityApp) {
            return self.antigravity_roots(
                harness,
                &crate::db::get_antigravity_dir(),
                &crate::paths::antigravity_app_dir(),
            );
        }
        self.roots_with_primary(harness, harness.primary_root().as_deref())
    }

    fn antigravity_roots(&self, harness: Harness, cli: &Path, app: &Path) -> Vec<PathBuf> {
        let cli = absolute_root(cli);
        let app = absolute_root(app);
        let mut app_roots = self.roots_with_primary(Harness::AntigravityApp, Some(&app));
        // An explicit CLI primary takes precedence over App extras. The App
        // owns its primary and any roots listed as extras for both collectors.
        if cli != app {
            app_roots.retain(|root| root != &cli);
        }
        if harness == Harness::AntigravityApp {
            return app_roots;
        }
        let mut cli_roots = self.roots_with_primary(Harness::Antigravity, Some(&cli));
        cli_roots.retain(|root| !app_roots.contains(root));
        cli_roots
    }

    fn roots_with_primary(&self, harness: Harness, primary: Option<&Path>) -> Vec<PathBuf> {
        let mut roots: Vec<_> = primary.into_iter().map(Path::to_path_buf).collect();
        if let Some(additional) = self.additional_sources.get(&harness) {
            roots.extend(additional.iter().cloned());
        }
        // Copilot CLI and App share the same home layout. A configured Copilot
        // home can contain both kinds of sessions, just like the default home.
        if harness == Harness::CopilotApp {
            if let Some(additional) = self.additional_sources.get(&Harness::Copilot) {
                roots.extend(additional.iter().cloned());
            }
        }
        deduplicate_roots(roots)
    }

    /// Configured extra roots only, for collectors whose primary sources are
    /// discovered separately (Claude Code and OMP profiles).
    pub(crate) fn additional(&self, harness: Harness) -> &[PathBuf] {
        self.additional_sources
            .get(&harness)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
}

pub(crate) fn absolute_root(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(path)
        }
    })
}

pub(crate) fn deduplicate_roots(roots: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    roots
        .into_iter()
        .map(|path| absolute_root(&path))
        .filter(|path| seen.insert(path.clone()))
        .collect()
}

pub(crate) fn configured_roots(harness: Harness) -> Result<Vec<PathBuf>, String> {
    Ok(SourceConfig::load()?.roots(harness))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_update_config_and_empty_documents_keep_default_sources() {
        for yaml in [
            "",
            "# comment\n",
            "auto_update: yes\nupdate_check_interval: '7'\n",
        ] {
            let config = SourceConfig::parse(yaml, Path::new("config.yaml")).unwrap();
            assert!(config.additional_sources.is_empty());
            assert_eq!(
                config.roots(Harness::Codex),
                vec![absolute_root(&crate::db::get_codex_dir())]
            );
        }
    }

    #[test]
    fn paths_accept_yaml_quotes_home_prefixes_and_config_relative_locations() {
        let base = std::env::temp_dir().join("insights-config-tests");
        let config = SourceConfig::parse(
            "additional_sources:\n  codex:\n    - '../Cloud Drive/laptop/.codex'\n    - '~/cloud/desktop/.codex'\n    - '$HOME/cloud/desktop/.codex'\n    - '../Cloud Drive/hash # directory/.codex'\n  claude: []\n",
            &base.join("config.yaml"),
        ).unwrap();
        let roots = config.roots(Harness::Codex);
        assert!(roots.contains(&base.join("../Cloud Drive/laptop/.codex")));
        assert!(roots.contains(&base.join("../Cloud Drive/hash # directory/.codex")));
        if let Some(home) = dirs::home_dir() {
            assert_eq!(
                roots
                    .iter()
                    .filter(|p| **p == home.join("cloud/desktop/.codex"))
                    .count(),
                1
            );
        }
        assert_eq!(config.roots(Harness::Claude).len(), 1);
    }

    #[test]
    fn every_harness_accepts_multiple_roots_and_copilot_shares_app_homes() {
        let keys = [
            "antigravity",
            "antigravity_app",
            "copilot",
            "copilot_app",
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
        let yaml = format!(
            "additional_sources:\n{}",
            keys.iter()
                .map(|key| format!("  {key}: ['first/{key}', 'second/{key}']\n"))
                .collect::<String>()
        );
        let config = SourceConfig::parse(&yaml, Path::new("config.yaml")).unwrap();
        assert_eq!(config.additional_sources.len(), keys.len());
        for (harness, paths) in &config.additional_sources {
            assert_eq!(paths.len(), 2);
            assert!(paths
                .iter()
                .all(|path| config.roots(*harness).contains(path)));
        }
        for path in &config.additional_sources[&Harness::Copilot] {
            assert!(config.roots(Harness::CopilotApp).contains(path));
        }
    }

    #[test]
    fn invalid_source_shapes_and_typos_report_the_config_file() {
        for yaml in [
            "additional_sources: [codex]",
            "additional_sources: {codxe: []}",
            "additional_sources: {codex: /tmp/codex}",
            "additional_sources: {codex: ['']}",
            "additional_sources: {codex: ['   ']}",
            "additional_sources: {codex: [}",
        ] {
            let error = SourceConfig::parse(yaml, Path::new("test-config.yaml")).unwrap_err();
            assert!(error.contains("test-config.yaml"), "{error}");
        }
    }

    #[test]
    fn additional_sources_report_marks_duplicate_and_missing_roots() {
        let root =
            std::env::temp_dir().join(format!("insights-source-report-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("config.yaml");
        let config = SourceConfig::parse(
            "additional_sources:\n  codex: ['.', '.', 'missing']\n",
            &path,
        )
        .unwrap();
        let report = config.additional_sources_report(&path).unwrap();
        assert!(report.contains(&path.display().to_string()));
        assert_eq!(report.matches("與其他來源重複，已略過").count(), 1);
        assert!(report.contains("missing（目前找不到目錄）"));
        assert!(SourceConfig::default()
            .additional_sources_report(&path)
            .is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn repeated_and_symlinked_roots_are_scanned_once() {
        let root =
            std::env::temp_dir().join(format!("insights-source-links-{}", std::process::id()));
        std::fs::create_dir_all(root.join("original")).unwrap();
        std::os::unix::fs::symlink(root.join("original"), root.join("alias")).unwrap();
        assert_eq!(
            deduplicate_roots(vec![
                root.join("original"),
                root.join("alias"),
                root.join("original/.")
            ])
            .len(),
            1
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn antigravity_cli_and_app_homes_are_never_scanned_twice() {
        let base = std::env::temp_dir().join("insights-antigravity-roots");
        let cli = base.join("antigravity-cli");
        let app = base.join("antigravity");
        let cli_extra = base.join("laptop-cli");
        let shared_extra = base.join("laptop-app");
        let config = SourceConfig {
            additional_sources: BTreeMap::from([
                (
                    Harness::Antigravity,
                    vec![app.clone(), cli_extra.clone(), shared_extra.clone()],
                ),
                (
                    Harness::AntigravityApp,
                    vec![cli.clone(), shared_extra.clone()],
                ),
            ]),
        };

        assert_eq!(
            config.antigravity_roots(Harness::Antigravity, &cli, &app),
            vec![cli.clone(), cli_extra]
        );
        assert_eq!(
            config.antigravity_roots(Harness::AntigravityApp, &cli, &app),
            vec![app.clone(), shared_extra]
        );
        assert!(!config
            .antigravity_roots(Harness::Antigravity, &app, &app)
            .contains(&app));
    }
}
