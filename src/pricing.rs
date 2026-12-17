use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone)]
pub struct PricingRule {
    pub model_name: String,
    pub input_price: f64,
    pub cache_input_price: f64,
    pub output_price: f64,
}

pub const SESSION_PRICING_MODELS: [&str; 3] = ["glm-5.3", "deepseek-v4.1-flash", "glm-5.3-flash"];

pub fn is_supported_session_pricing_model(model: &str) -> bool {
    SESSION_PRICING_MODELS.contains(&model)
}

#[derive(Debug, Clone, Serialize)]
pub struct PricingEntry {
    pub model_name: String,
    pub deployment_type: String,
    pub unit: String,
    pub input_price: f64,
    pub cache_input_price: f64,
    pub output_price: f64,
    pub batch_api_price: String,
    #[serde(skip)]
    pub(crate) context_tiers: Vec<(u64, PricingRule)>,
}

const MODELS_DEV_URL: &str = "https://models.dev/api.json";
const MODELS_DEV_CACHE_FILE: &str = "models-dev-pricing.json";
const MODELS_DEV_CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);
const MODELS_DEV_MAX_BYTES: u64 = 10 * 1024 * 1024;
const MODELS_DEV_RULE_PREFIX: &str = "models.dev:";

#[derive(Default)]
struct ModelsDevPricingCache {
    modified: Option<SystemTime>,
    entries: Vec<PricingEntry>,
}

static MODELS_DEV_PRICING_CACHE: LazyLock<Mutex<ModelsDevPricingCache>> =
    LazyLock::new(|| Mutex::new(ModelsDevPricingCache::default()));

fn models_dev_cache_path() -> PathBuf {
    crate::db::get_insights_dir().join(MODELS_DEV_CACHE_FILE)
}

fn models_dev_cache_is_stale() -> bool {
    fs::metadata(models_dev_cache_path())
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_none_or(|age| age >= MODELS_DEV_CACHE_TTL)
}

/// Refreshes the local models.dev cache when it is absent or stale, then
/// rechecks hourly for long-running dashboard processes. The dashboard keeps
/// using the last valid cache when the network is unavailable.
pub fn spawn_models_dev_pricing_refresh() {
    tokio::spawn(async {
        loop {
            if models_dev_cache_is_stale() {
                if let Err(error) = refresh_models_dev_pricing_cache().await {
                    eprintln!("更新 models.dev 模型價格快取失敗：{error}");
                }
            }
            tokio::time::sleep(Duration::from_secs(60 * 60)).await;
        }
    });
}

async fn refresh_models_dev_pricing_cache() -> Result<(), String> {
    let client = reqwest::Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| format!("建立 models.dev HTTP client 失敗：{error}"))?;
    let response = client
        .get(MODELS_DEV_URL)
        .send()
        .await
        .map_err(|error| format!("下載 models.dev 價格資料失敗：{error}"))?
        .error_for_status()
        .map_err(|error| format!("models.dev 回應失敗：{error}"))?;
    if response
        .content_length()
        .is_some_and(|length| length > MODELS_DEV_MAX_BYTES)
    {
        return Err(format!(
            "models.dev 價格資料超過 {MODELS_DEV_MAX_BYTES} bytes 安全上限"
        ));
    }
    let body = response
        .text()
        .await
        .map_err(|error| format!("讀取 models.dev 價格資料失敗：{error}"))?;
    if body.len() as u64 > MODELS_DEV_MAX_BYTES {
        return Err(format!(
            "models.dev 價格資料超過 {MODELS_DEV_MAX_BYTES} bytes 安全上限"
        ));
    }
    let value: Value = serde_json::from_str(&body)
        .map_err(|error| format!("models.dev JSON 格式無效：{error}"))?;
    if models_dev_pricing_entries(&value).is_empty() {
        return Err("models.dev 價格資料不含任何可用模型".to_string());
    }

    let cache_path = models_dev_cache_path();
    let parent = cache_path
        .parent()
        .ok_or_else(|| "models.dev 快取路徑無效".to_string())?;
    fs::create_dir_all(parent).map_err(|error| format!("建立 models.dev 快取目錄失敗：{error}"))?;
    let temporary_path = cache_path.with_extension("json.tmp");
    fs::write(&temporary_path, body)
        .map_err(|error| format!("寫入 models.dev 快取失敗：{error}"))?;
    fs::rename(&temporary_path, &cache_path)
        .map_err(|error| format!("套用 models.dev 快取失敗：{error}"))?;
    Ok(())
}

fn models_dev_pricing_entries(value: &Value) -> Vec<PricingEntry> {
    let mut entries = Vec::new();
    let Some(providers) = value.as_object() else {
        return entries;
    };
    for (provider_id, provider) in providers {
        let Some(models) = provider.get("models").and_then(Value::as_object) else {
            continue;
        };
        for (model_key, model) in models {
            let Some(cost) = model.get("cost") else {
                continue;
            };
            let Some((input_price, cache_input_price, output_price)) =
                models_dev_token_prices(cost)
            else {
                continue;
            };
            let model_id = model
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| !id.trim().is_empty())
                .unwrap_or(model_key);
            let model_name = format!("{provider_id}/{model_id}");
            let context_tiers = cost
                .get("tiers")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|cost| {
                    let tier = cost.get("tier")?;
                    if tier.get("type")?.as_str()? != "context" {
                        return None;
                    }
                    let threshold = tier.get("size")?.as_u64()?;
                    let (input_price, cache_input_price, output_price) =
                        models_dev_token_prices(cost)?;
                    Some((
                        threshold,
                        PricingRule {
                            model_name: model_name.clone(),
                            input_price,
                            cache_input_price,
                            output_price,
                        },
                    ))
                })
                .collect();
            entries.push(PricingEntry {
                model_name,
                deployment_type: format!("models.dev ({provider_id})"),
                unit: "1M Tokens".to_string(),
                input_price,
                cache_input_price,
                output_price,
                batch_api_price: "N/A".to_string(),
                context_tiers,
            });
        }
    }
    entries
}

fn models_dev_token_prices(cost: &Value) -> Option<(f64, f64, f64)> {
    let price = |key| {
        cost.get(key)
            .and_then(Value::as_f64)
            .filter(|price| price.is_finite() && *price >= 0.0)
    };
    let input = price("input")?;
    Some((
        input,
        price("cache_read").unwrap_or(input),
        price("output")?,
    ))
}

fn load_models_dev_pricing_entries() -> Vec<PricingEntry> {
    let cache_path = models_dev_cache_path();
    let modified = fs::metadata(&cache_path)
        .and_then(|metadata| metadata.modified())
        .ok();
    let mut cache = MODELS_DEV_PRICING_CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if cache.modified == modified {
        return cache.entries.clone();
    }

    let entries = fs::read_to_string(cache_path)
        .ok()
        .and_then(|body| serde_json::from_str::<Value>(&body).ok())
        .map(|value| models_dev_pricing_entries(&value))
        .unwrap_or_default();
    cache.modified = modified;
    cache.entries = entries.clone();
    entries
}

fn fallback_pricing_entries() -> Vec<PricingEntry> {
    vec![
        PricingEntry {
            model_name: "Gemini 3.5 Flash".to_string(),
            deployment_type: "Google AI".to_string(),
            unit: "1M Tokens".to_string(),
            input_price: 1.50,
            cache_input_price: 0.375,
            output_price: 9.00,
            batch_api_price: "0.75/0.1875/4.50".to_string(),
            context_tiers: Vec::new(),
        },
        PricingEntry {
            model_name: "Gemini 1.5 Flash".to_string(),
            deployment_type: "Google AI".to_string(),
            unit: "1M Tokens".to_string(),
            input_price: 0.075,
            cache_input_price: 0.01875,
            output_price: 0.30,
            batch_api_price: "0.0375/0.009375/0.15".to_string(),
            context_tiers: Vec::new(),
        },
        PricingEntry {
            model_name: "Gemini 1.5 Pro".to_string(),
            deployment_type: "Google AI".to_string(),
            unit: "1M Tokens".to_string(),
            input_price: 1.25,
            cache_input_price: 0.3125,
            output_price: 5.00,
            batch_api_price: "0.625/0.15625/2.50".to_string(),
            context_tiers: Vec::new(),
        },
        PricingEntry {
            model_name: "Gemini 2.0 Flash".to_string(),
            deployment_type: "Google AI".to_string(),
            unit: "1M Tokens".to_string(),
            input_price: 0.10,
            cache_input_price: 0.025,
            output_price: 0.40,
            batch_api_price: "0.05/0.0125/0.20".to_string(),
            context_tiers: Vec::new(),
        },
        PricingEntry {
            model_name: "glm-5.3".to_string(),
            deployment_type: "Cloud".to_string(),
            unit: "1M Tokens".to_string(),
            input_price: 1.40,
            cache_input_price: 0.26,
            output_price: 4.40,
            batch_api_price: "N/A".to_string(),
            context_tiers: Vec::new(),
        },
        PricingEntry {
            model_name: "deepseek-v4.1-flash".to_string(),
            deployment_type: "Cloud".to_string(),
            unit: "1M Tokens".to_string(),
            input_price: 0.30,
            cache_input_price: 0.006,
            output_price: 1.20,
            batch_api_price: "N/A".to_string(),
            context_tiers: Vec::new(),
        },
        PricingEntry {
            model_name: "glm-5.3-flash".to_string(),
            deployment_type: "Cloud".to_string(),
            unit: "1M Tokens".to_string(),
            input_price: 0.15,
            cache_input_price: 0.03,
            output_price: 0.50,
            batch_api_price: "N/A".to_string(),
            context_tiers: Vec::new(),
        },
    ]
}

fn load_pricing_entries() -> Vec<PricingEntry> {
    // models.dev provides current model prices; the bundled CSV remains the
    // offline fallback and retains every provider-specific display row.
    let mut entries = load_models_dev_pricing_entries();
    let file_path =
        crate::paths::find_resource("pricing.csv").unwrap_or_else(|| PathBuf::from("pricing.csv"));
    if let Ok(file) = File::open(&file_path) {
        let reader = BufReader::new(file);
        let mut lines = reader.lines();
        if let Some(Ok(_header)) = lines.next() {
            for line in lines.map_while(Result::ok) {
                let parts: Vec<&str> = line.split(',').collect();
                if parts.len() >= 6 {
                    let model_name = parts[0].trim().to_string();
                    let input_price = parts[3].trim().parse::<f64>().unwrap_or(0.0);
                    let cache_input_price = parts[4].trim().parse::<f64>().unwrap_or(0.0);
                    let output_price = parts[5].trim().parse::<f64>().unwrap_or(0.0);
                    entries.push(PricingEntry {
                        model_name,
                        deployment_type: parts[1].trim().to_string(),
                        unit: parts[2].trim().to_string(),
                        input_price,
                        cache_input_price,
                        output_price,
                        batch_api_price: parts
                            .get(6)
                            .map_or_else(|| "N/A".to_string(), |value| value.trim().to_string()),
                        context_tiers: Vec::new(),
                    });
                }
            }
        }
    }
    if entries.is_empty() {
        return fallback_pricing_entries();
    }
    let fallback_entries = fallback_pricing_entries();
    for fallback in fallback_entries
        .iter()
        .filter(|entry| is_supported_session_pricing_model(&entry.model_name))
    {
        if !entries
            .iter()
            .any(|entry| entry.model_name.eq_ignore_ascii_case(&fallback.model_name))
        {
            entries.push(fallback.clone());
        }
    }
    entries
}

#[cfg(test)]
fn load_pricing_rules() -> Vec<PricingRule> {
    PreparedPricingRules::from_entries(load_pricing_entries(), Default::default()).rules
}

/// 每次載入費率時重讀自訂價格，讓報表在設定修改後立即使用新費率。
pub fn load_prepared_pricing_rules() -> PreparedPricingRules {
    let entries = load_pricing_entries();
    let overrides = crate::pricing_config::load_overrides(&entries);
    report_pricing_config_warnings(&overrides.warnings, true);
    PreparedPricingRules::from_entries(entries, overrides)
}

pub(crate) fn pricing_config_startup_report() -> Option<String> {
    let overrides = crate::pricing_config::load_overrides(&load_pricing_entries());
    let report = crate::pricing_config::startup_report(&overrides);
    report_pricing_config_warnings(&overrides.warnings, false);
    report
}

fn report_pricing_config_warnings(warnings: &[String], emit: bool) {
    if warnings.is_empty() {
        return;
    }
    static REPORTED: LazyLock<Mutex<HashSet<String>>> =
        LazyLock::new(|| Mutex::new(HashSet::new()));
    let mut reported = REPORTED
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for warning in warnings {
        if reported.insert(warning.clone()) && emit {
            eprintln!("⚠️ 自訂模型價格設定：{warning}");
        }
    }
}

pub(crate) fn load_pricing_table_entries() -> Vec<PricingEntry> {
    let entries = load_pricing_entries();
    let overrides = crate::pricing_config::load_overrides(&entries);
    report_pricing_config_warnings(&overrides.warnings, true);
    merge_pricing_entries(entries, overrides.entries)
}

// A flat override replaces every default row for the exact normalized label,
// including CSV long-context rows for that model.
fn merge_pricing_entries(
    entries: Vec<PricingEntry>,
    mut overrides: Vec<PricingEntry>,
) -> Vec<PricingEntry> {
    if overrides.is_empty() {
        return entries;
    }
    let shadowed: HashSet<_> = overrides
        .iter()
        .map(|entry| parse_threshold_rule(&entry.model_name).0)
        .collect();
    overrides.extend(
        entries
            .into_iter()
            .filter(|entry| !shadowed.contains(&parse_threshold_rule(&entry.model_name).0)),
    );
    overrides
}

/// Parsed long-context threshold marker from a pricing rule label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ThresholdRule {
    is_greater: bool,
    threshold_tokens: u64,
}

/// Parse a model/rule label into a normalized base name and optional threshold.
///
/// Threshold labels have appeared as `(>272k)`, `(>272k context length)`, and
/// `(>200k)`. Parse the number instead of coupling matching to one boundary.
pub(crate) fn parse_threshold_rule(name: &str) -> (String, Option<ThresholdRule>) {
    let lower = name.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let context_length: Vec<char> = "context length".chars().collect();
    let mut threshold = None;
    let mut cleaned = String::with_capacity(lower.len());
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c == '>' || c == '<' {
            let is_greater = c == '>';
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_ascii_whitespace() {
                j += 1;
            }

            let digits_start = j;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }

            if j > digits_start && j < chars.len() && chars[j] == 'k' {
                let digits: String = chars[digits_start..j].iter().collect();
                if let Ok(value) = digits.parse::<u64>() {
                    if threshold.is_none() {
                        threshold = Some(ThresholdRule {
                            is_greater,
                            threshold_tokens: value.saturating_mul(1_000),
                        });
                    }

                    j += 1;
                    while j < chars.len() && chars[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    if chars
                        .get(j..j + context_length.len())
                        .is_some_and(|suffix| suffix == context_length.as_slice())
                    {
                        j += context_length.len();
                    }
                    while j < chars.len() && chars[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    if j < chars.len() && chars[j] == ')' {
                        j += 1;
                    }

                    i = j;
                    continue;
                }
            }
        }

        cleaned.push(c);
        i += 1;
    }

    let normalized = cleaned.chars().filter(|c| c.is_alphanumeric()).collect();
    (normalized, threshold)
}

fn threshold_matches(rule: ThresholdRule, prompt_tokens: u64) -> bool {
    if rule.is_greater {
        prompt_tokens > rule.threshold_tokens
    } else {
        prompt_tokens <= rule.threshold_tokens
    }
}

fn rule_applies_to_context(
    rule_base: &str,
    rule_threshold: Option<ThresholdRule>,
    model_base: &str,
    prompt_tokens: u64,
    contains_match: bool,
) -> bool {
    if rule_base.is_empty() {
        return false;
    }

    let base_matches = if contains_match && rule_base.starts_with("swe") {
        // Unpriced SWE variants must not inherit a different version or Lightning rate.
        model_base.ends_with(rule_base)
    } else if contains_match {
        model_base.contains(rule_base) || rule_base.contains(model_base)
    } else {
        rule_base == model_base
    };
    if !base_matches {
        return false;
    }

    rule_threshold
        .map(|threshold| threshold_matches(threshold, prompt_tokens))
        .unwrap_or(true)
}

#[allow(dead_code)]
pub fn normalize_model_name(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// 已解析的單筆價格規則：把模型標籤的閾值解析與 Claude 判定提前算好，
/// 讓每筆 usage 的計價不必重複做字串剖析。
#[derive(Debug, Clone)]
struct PreparedRule {
    base: String,
    model_id_base: String,
    threshold: Option<ThresholdRule>,
    is_claude: bool,
    is_models_dev: bool,
    context_tiers: Vec<(u64, PricingRule)>,
}

/// 預先解析完成的價格規則集。
///
/// `find_pricing_rule` 原本每比對一個模型就對所有規則重新做一次
/// `parse_threshold_rule`（每次都有多次字串配置），在數萬筆 usage 的
/// 月報聚合下會佔掉絕大多數 CPU 時間；此型別把解析成本降為一次。
#[derive(Debug, Clone)]
pub struct PreparedPricingRules {
    rules: Vec<PricingRule>,
    parsed: Vec<PreparedRule>,
    aliases: Vec<(String, String)>,
    custom_count: usize,
}

impl PreparedPricingRules {
    fn from_entries(
        entries: Vec<PricingEntry>,
        mut overrides: crate::pricing_config::PricingOverrides,
    ) -> Self {
        let custom_count = overrides.entries.len() - overrides.aliases.len();
        overrides.entries.truncate(custom_count);
        let (rules, context_tiers): (Vec<_>, Vec<_>) =
            merge_pricing_entries(entries, overrides.entries)
                .into_iter()
                .map(|entry| {
                    let rule = PricingRule {
                        model_name: if entry.deployment_type.starts_with("models.dev ") {
                            format!("{MODELS_DEV_RULE_PREFIX}{}", entry.model_name)
                        } else {
                            entry.model_name
                        },
                        input_price: entry.input_price,
                        cache_input_price: entry.cache_input_price,
                        output_price: entry.output_price,
                    };
                    (rule, entry.context_tiers)
                })
                .unzip();
        let mut prepared = Self::from_rules(rules);
        // Longer keys match decorated model names before shorter keys.
        overrides
            .aliases
            .sort_by_key(|(key, _)| std::cmp::Reverse(key.len()));
        prepared.aliases = overrides.aliases;
        prepared.custom_count = custom_count;
        for (rule, tiers) in prepared.parsed.iter_mut().zip(context_tiers) {
            rule.context_tiers = tiers;
        }
        prepared
    }

    pub fn from_rules(rules: Vec<PricingRule>) -> Self {
        let parsed = rules
            .iter()
            .map(|rule| {
                let (rule_name, is_models_dev) = rule
                    .model_name
                    .strip_prefix(MODELS_DEV_RULE_PREFIX)
                    .map_or((&rule.model_name[..], false), |name| (name, true));
                let (base, threshold) = parse_threshold_rule(rule_name);
                let model_id_base = rule_name
                    .rsplit_once('/')
                    .map_or_else(|| base.clone(), |(_, id)| normalize_model_name(id));
                let is_claude = rule_name.to_ascii_lowercase().contains("claude");
                PreparedRule {
                    base,
                    model_id_base,
                    threshold,
                    is_claude,
                    is_models_dev,
                    context_tiers: Vec::new(),
                }
            })
            .collect();
        Self {
            rules,
            parsed,
            aliases: Vec::new(),
            custom_count: 0,
        }
    }

    /// 依正規化模型名找出別名目標；比對順序為「完全相等」優先，其次取最長的
    /// 子字串別名鍵（`aliases` 已排序），以吸收 `:1017`、` · low` 之類的裝飾。
    fn resolve_alias(&self, model_base: &str) -> Option<&str> {
        if self.parsed[..self.custom_count]
            .iter()
            .any(|rule| rule.base == model_base)
        {
            return None;
        }
        self.aliases
            .iter()
            .find(|(key, _)| model_base.contains(key.as_str()))
            .map(|(_, target)| target.as_str())
    }

    /// 與自由函式 `calculate_usage_cost` 相同的參數與錯誤語意，但走預先解析的規則。
    #[allow(clippy::too_many_arguments)]
    pub fn calculate_usage_cost(
        &self,
        model_name: Option<&str>,
        input: u64,
        output: u64,
        cache_read: u64,
        cache_write_5m: u64,
        cache_write_1h: u64,
    ) -> Result<f64, String> {
        if input == 0
            && output == 0
            && cache_read == 0
            && cache_write_5m == 0
            && cache_write_1h == 0
        {
            return Ok(0.0);
        }

        let model_name = model_name
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .ok_or_else(|| "缺少模型名稱，無法估算成本".to_string())?;
        self.calculate_cost(
            model_name,
            input,
            output,
            cache_read,
            cache_write_5m,
            cache_write_1h,
        )
    }

    fn find_rule_index(
        &self,
        model_base: &str,
        prompt_tokens: u64,
        contains_match: bool,
    ) -> Option<usize> {
        let mut best_rule = None;
        let mut best_base_len = 0;
        let mut best_model_extends_rule = false;
        let mut best_has_threshold = false;

        for (index, prepared) in self.parsed.iter().enumerate() {
            if contains_match && prepared.is_models_dev {
                continue;
            }
            if !rule_applies_to_context(
                &prepared.base,
                prepared.threshold,
                model_base,
                prompt_tokens,
                contains_match,
            ) {
                continue;
            }

            let base_len = prepared.base.len();
            let has_threshold = prepared.threshold.is_some();
            let model_extends_rule = model_base.contains(&prepared.base);
            let uses_more_source_specificity = model_extends_rule && !best_model_extends_rule;
            let is_more_specific = model_extends_rule == best_model_extends_rule
                && if model_extends_rule {
                    base_len > best_base_len
                } else {
                    base_len < best_base_len
                };
            let has_same_base_with_threshold =
                base_len == best_base_len && has_threshold && !best_has_threshold;
            if best_rule.is_none()
                || uses_more_source_specificity
                || is_more_specific
                || has_same_base_with_threshold
            {
                best_rule = Some(index);
                best_base_len = base_len;
                best_model_extends_rule = model_extends_rule;
                best_has_threshold = has_threshold;
            }
        }

        best_rule
    }

    fn find_models_dev_rule_index(&self, model_id_base: &str, prompt_tokens: u64) -> Option<usize> {
        self.parsed
            .iter()
            .enumerate()
            .filter(|(_, prepared)| {
                prepared.is_models_dev
                    && prepared.model_id_base == model_id_base
                    && prepared
                        .threshold
                        .map(|threshold| threshold_matches(threshold, prompt_tokens))
                        .unwrap_or(true)
            })
            .min_by_key(|(index, _)| &self.rules[*index].model_name)
            .map(|(index, _)| index)
    }

    fn calculate_rule_cost(
        rule: &PricingRule,
        input: u64,
        output: u64,
        cache_read: u64,
        cache_write_5m: u64,
        cache_write_1h: u64,
    ) -> f64 {
        let input_cost = (input as f64 / 1_000_000.0) * rule.input_price;
        let cache_cost = (cache_read as f64 / 1_000_000.0) * rule.cache_input_price;
        let cache_write_5m_cost = (cache_write_5m as f64 / 1_000_000.0) * rule.input_price * 1.25;
        let cache_write_1h_cost = (cache_write_1h as f64 / 1_000_000.0) * rule.input_price * 2.0;
        let output_cost = (output as f64 / 1_000_000.0) * rule.output_price;
        input_cost + cache_cost + cache_write_5m_cost + cache_write_1h_cost + output_cost
    }

    #[allow(clippy::too_many_arguments)]
    pub fn calculate_omp_usage_cost(
        &self,
        model_name: Option<&str>,
        input: u64,
        output: u64,
        cache_read: u64,
        cache_write_5m: u64,
        cache_write_1h: u64,
    ) -> Result<f64, String> {
        if input == 0
            && output == 0
            && cache_read == 0
            && cache_write_5m == 0
            && cache_write_1h == 0
        {
            return Ok(0.0);
        }
        let model_name = model_name
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .ok_or_else(|| "缺少模型名稱，無法估算成本".to_string())?;
        let prompt_tokens = input.saturating_add(cache_read);
        let (model_base, _) = parse_threshold_rule(model_name);
        let alias = self.resolve_alias(&model_base);
        let index = if let Some(target) = alias {
            let target_base = parse_threshold_rule(target).0;
            self.parsed
                .iter()
                .position(|rule| rule.is_models_dev && rule.base == target_base)
        } else {
            let model_id = model_name.rsplit_once('/').map_or(model_name, |(_, id)| id);
            let model_id_base = normalize_model_name(model_id);
            let custom = &self.parsed[..self.custom_count];
            if let Some(custom_index) = custom
                .iter()
                .position(|rule| rule.base == model_base)
                .or_else(|| custom.iter().position(|rule| rule.base == model_id_base))
            {
                return self.calculate_cost(
                    &self.rules[custom_index].model_name,
                    input,
                    output,
                    cache_read,
                    cache_write_5m,
                    cache_write_1h,
                );
            }
            self.find_models_dev_rule_index(&model_id_base, prompt_tokens)
        };
        if let Some(index) = index {
            return Ok(Self::calculate_rule_cost(
                self.context_rule(index, prompt_tokens),
                input,
                output,
                cache_read,
                0,
                0,
            ));
        }
        self.calculate_cost(
            model_name,
            input,
            output,
            cache_read,
            cache_write_5m,
            cache_write_1h,
        )
    }

    fn context_rule(&self, index: usize, prompt_tokens: u64) -> &PricingRule {
        self.parsed[index]
            .context_tiers
            .iter()
            .filter(|(threshold, _)| prompt_tokens > *threshold)
            .max_by_key(|(threshold, _)| *threshold)
            .map_or(&self.rules[index], |(_, rule)| rule)
    }

    /// 與 `calculate_cost` 相同的計價邏輯，但規則標籤只解析一次。
    pub fn calculate_cost(
        &self,
        model_name: &str,
        input: u64,
        output: u64,
        cache_read: u64,
        cache_write_5m: u64,
        cache_write_1h: u64,
    ) -> Result<f64, String> {
        if input == 0
            && output == 0
            && cache_read == 0
            && cache_write_5m == 0
            && cache_write_1h == 0
        {
            return Ok(0.0);
        }

        let (original_base, _) = parse_threshold_rule(model_name);
        if original_base.is_empty() {
            return Err(format!(
                "模型名稱為空，無法估算成本。來源模型：{}",
                model_name
            ));
        }

        // `config.yaml` 的別名：直接改用目標模型計價，等同該模型的完整價格規則。
        let alias_target = self.resolve_alias(&original_base);
        let m_base = match alias_target {
            Some(target) => parse_threshold_rule(target).0,
            None => original_base,
        };
        if m_base.is_empty() {
            return Err(format!(
                "別名目標為空，無法估算成本。來源模型：{}",
                model_name
            ));
        }

        let is_claude_model = self.parsed.iter().any(|prepared| {
            !prepared.base.is_empty()
                && (prepared.base == m_base
                    || m_base.contains(&prepared.base)
                    || prepared.base.contains(&m_base))
                && prepared.is_claude
        });
        let (priced_cache_write_5m, priced_cache_write_1h) = if is_claude_model {
            (cache_write_5m, cache_write_1h)
        } else {
            (0, 0)
        };
        // Provider long-context tiers apply to prompt tokens. Output tokens do not
        // increase the prompt size; cached reads and Claude cache writes do.
        let prompt_tokens = input
            .saturating_add(cache_read)
            .saturating_add(priced_cache_write_5m)
            .saturating_add(priced_cache_write_1h);

        // 1. Exact base name match (threshold-aware)
        let matched_index = self
            .find_rule_index(&m_base, prompt_tokens, false)
            // 2. Fallback: contains base name match
            .or_else(|| self.find_rule_index(&m_base, prompt_tokens, true));

        matched_index
            .map(|index| {
                Self::calculate_rule_cost(
                    if alias_target.is_some() {
                        self.context_rule(index, prompt_tokens)
                    } else {
                        &self.rules[index]
                    },
                    input,
                    output,
                    cache_read,
                    priced_cache_write_5m,
                    priced_cache_write_1h,
                )
            })
            .ok_or_else(|| match alias_target {
                Some(target) => format!(
                    "找不到可用的模型價格規則：{model_name}（別名目標「{target}」也沒有對應的價格規則）"
                ),
                None => format!("找不到可用的模型價格規則：{model_name}"),
            })
    }
}

/// 便利建構子：直接由規則清單建立。
impl From<Vec<PricingRule>> for PreparedPricingRules {
    fn from(rules: Vec<PricingRule>) -> Self {
        Self::from_rules(rules)
    }
}

/// 測試用相容介面：直接以 `&[PricingRule]` 計價（每次呼叫都會解析規則，
/// 正式程式碼請改用 `PreparedPricingRules`）。
#[cfg(test)]
fn calculate_cost(
    rules: &[PricingRule],
    model_name: &str,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write_5m: u64,
    cache_write_1h: u64,
) -> Result<f64, String> {
    PreparedPricingRules::from_rules(rules.to_vec()).calculate_cost(
        model_name,
        input,
        output,
        cache_read,
        cache_write_5m,
        cache_write_1h,
    )
}

#[cfg(test)]
fn calculate_usage_cost(
    rules: &[PricingRule],
    model_name: Option<&str>,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write_5m: u64,
    cache_write_1h: u64,
) -> Result<f64, String> {
    if input == 0 && output == 0 && cache_read == 0 && cache_write_5m == 0 && cache_write_1h == 0 {
        return Ok(0.0);
    }

    let model_name = model_name
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| "缺少模型名稱，無法估算成本".to_string())?;
    calculate_cost(
        rules,
        model_name,
        input,
        output,
        cache_read,
        cache_write_5m,
        cache_write_1h,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upstream_v1_6_5_models_use_packaged_pricing() {
        let rules: Vec<_> = load_pricing_rules()
            .into_iter()
            .filter(|rule| !rule.model_name.starts_with(MODELS_DEV_RULE_PREFIX))
            .collect();
        for (model, input_price, cache_price, output_price) in [
            ("mimo-v2.6-pro", 0.435, 0.0036, 0.87),
            ("MiMo-V2.6-Pro", 0.435, 0.0036, 0.87),
            ("xiaomi/mimo-v2.6-pro", 0.435, 0.0036, 0.87),
            ("mimo-v2.6-flash", 0.14, 0.0028, 0.28),
            ("MiMo-V2.6-Flash", 0.14, 0.0028, 0.28),
            ("xiaomi/mimo-v2.6-flash", 0.14, 0.0028, 0.28),
            ("kimi-k3.1-pro", 2.0, 0.2, 10.0),
            ("kimi-k3.1-pro:cloud", 2.0, 0.2, 10.0),
            ("Kimi K3.1 Pro", 2.0, 0.2, 10.0),
        ] {
            for (input, output, cache, expected) in [
                (1_000_000, 0, 0, input_price),
                (0, 1_000_000, 0, output_price),
                (0, 0, 1_000_000, cache_price),
                (
                    1_000_000,
                    1_000_000,
                    1_000_000,
                    input_price + output_price + cache_price,
                ),
            ] {
                let cost = calculate_cost(&rules, model, input, output, cache, 0, 0).unwrap();
                assert!(
                    (cost - expected).abs() < 1e-12,
                    "{model}: {cost}, expected {expected}"
                );
            }
        }
    }

    #[test]
    fn antigravity_gemini_4_models_use_packaged_standard_pricing() {
        let rules: Vec<_> = load_pricing_rules()
            .into_iter()
            .filter(|rule| !rule.model_name.starts_with(MODELS_DEV_RULE_PREFIX))
            .collect();
        for (models, input_price, cache_price, output_price) in [
            (
                &[
                    "Gemini 4 Carbon",
                    "Gemini 4 Carbon (Medium)",
                    "Gemini 4 Carbon (High)",
                    "Gemini 4 Carbon (Low)",
                    "gemini-4-carbon",
                    "Orchestrator (Carbon)",
                    "Orchestrator (Argon)",
                ][..],
                4.0,
                0.20,
                20.0,
            ),
            (
                &[
                    "Gemini 4 Hydrogen",
                    "Gemini 4 Hydrogen (Low)",
                    "Gemini 4 Hydrogen (Medium)",
                    "Gemini 4 Hydrogen (High)",
                    "Gemini 4 Hydrogen (Extra)",
                    "Gemini 4 Hydrogen (XHigh)",
                    "gemini-4-hydrogen",
                    "gemini-4-hydrogen-xhigh",
                ][..],
                1.50,
                0.075,
                7.50,
            ),
            (
                &[
                    "Gemini 4 Neon",
                    "Gemini 4 Neon (Low)",
                    "Gemini 4 Neon (Medium)",
                    "Gemini 4 Neon (High)",
                    "Gemini 4 Neon (Extra)",
                    "Orchestrator (Neon)",
                    "google/gemini-4-neon",
                    "gemini-4-neon-extra",
                ][..],
                3.00,
                0.15,
                15.00,
            ),
        ] {
            for &model in models {
                for (input, output, cache, expected) in [
                    (1_000_000, 0, 0, input_price),
                    (0, 1_000_000, 0, output_price),
                    (0, 0, 1_000_000, cache_price),
                ] {
                    let cost = calculate_cost(&rules, model, input, output, cache, 0, 0).unwrap();
                    assert!(
                        (cost - expected).abs() < 1e-9,
                        "{model}: {cost}, expected {expected}"
                    );
                }
            }
        }
    }

    #[test]
    fn gemini_4_argon_thinking_levels_use_packaged_pricing() {
        let rules: Vec<_> = load_pricing_rules()
            .into_iter()
            .filter(|rule| !rule.model_name.starts_with(MODELS_DEV_RULE_PREFIX))
            .collect();
        for model_name in [
            "Gemini 4 Argon",
            "Gemini 4 Argon (Medium)",
            "Gemini 4 Argon (High)",
            "Gemini 4 Argon (Low)",
            "gemini-4-argon",
            "google/gemini-4-argon",
            "gemini-4-argon-high",
        ] {
            let cost = calculate_usage_cost(
                &rules,
                Some(model_name),
                1_000_000,
                1_000_000,
                1_000_000,
                0,
                0,
            )
            .unwrap();
            assert!((cost - 12.10).abs() < 1e-9, "{model_name}: {cost}");
        }
    }

    #[test]
    fn devin_models_use_published_rates_without_pricing_free_tiers_as_lightning() {
        let rules: Vec<_> = load_pricing_rules()
            .into_iter()
            .filter(|rule| !rule.model_name.starts_with(MODELS_DEV_RULE_PREFIX))
            .collect();
        for (model, expected) in [
            ("swe-1.6", 3.20),
            ("swe-1.7", 3.20),
            ("swe-2-lightning", 6.10),
            ("muse-wonder-1.0", 24.20),
        ] {
            let cost =
                calculate_usage_cost(&rules, Some(model), 1_000_000, 1_000_000, 1_000_000, 0, 0)
                    .unwrap();
            assert!((cost - expected).abs() < 1e-9, "{model}: {cost}");
        }
        for model in ["swe-2", "swe-2-flash", "swe-3"] {
            assert!(
                calculate_usage_cost(&rules, Some(model), 1_000_000, 0, 0, 0, 0).is_err(),
                "{model}"
            );
        }
    }

    #[test]
    fn current_cache_pricing_uses_model_specific_rates() {
        let rules: Vec<_> = load_pricing_rules()
            .into_iter()
            .filter(|rule| !rule.model_name.starts_with(MODELS_DEV_RULE_PREFIX))
            .collect();
        for (models, input, cached, output, writes) in [
            (
                vec![
                    "MiniMax-M3.1-Flash",
                    "minimax-m3.1-flash",
                    "minimax/MiniMax-M3.1-Flash",
                    "MiniMax M3.1 Flash",
                ],
                0.15,
                0.015,
                0.60,
                false,
            ),
            (
                vec![
                    "deepseek-flash",
                    "DeepSeek-V4.1-Flash-1017",
                    "deepseek-v4-flash",
                ],
                0.30,
                0.006,
                1.20,
                false,
            ),
            (
                vec![
                    "claude-fable-5-1",
                    "Claude Fable 5.1",
                    "anthropic/claude-fable-5-1",
                ],
                10.0,
                0.25,
                50.0,
                true,
            ),
            (
                vec![
                    "fable-5.2",
                    "claude-fable-5-2",
                    "Claude Fable 5.2",
                    "anthropic/claude-fable-5-2",
                    "claude-mythos-5-2",
                    "Claude Mythos 5.2",
                    "anthropic/claude-mythos-5-2",
                ],
                8.0,
                0.20,
                40.0,
                true,
            ),
            (
                vec![
                    "fable-5.2-fast",
                    "claude-fable-5-2-fast",
                    "Claude Fable 5.2-fast",
                    "anthropic/claude-fable-5-2-fast",
                ],
                16.0,
                0.40,
                80.0,
                true,
            ),
            (
                vec![
                    "claude-mythos-5-1",
                    "Claude Mythos 5.1",
                    "anthropic/claude-mythos-5-1",
                ],
                10.0,
                0.25,
                50.0,
                true,
            ),
            (
                vec!["claude-fable-5", "claude-mythos-5"],
                10.0,
                1.0,
                50.0,
                true,
            ),
        ] {
            for model in models {
                for (tokens, expected) in [
                    ((1_000_000, 0, 0, 0, 0), input),
                    ((0, 1_000_000, 0, 0, 0), output),
                    ((0, 0, 1_000_000, 0, 0), cached),
                    (
                        (0, 0, 0, 1_000_000, 0),
                        if writes { input * 1.25 } else { 0.0 },
                    ),
                    (
                        (0, 0, 0, 0, 1_000_000),
                        if writes { input * 2.0 } else { 0.0 },
                    ),
                ] {
                    let (input, output, read, write_5m, write_1h) = tokens;
                    let cost = calculate_usage_cost(
                        &rules,
                        Some(model),
                        input,
                        output,
                        read,
                        write_5m,
                        write_1h,
                    )
                    .unwrap();
                    assert!((cost - expected).abs() < 1e-9, "{model} {tokens:?}: {cost}");
                }
            }
        }
    }

    #[test]
    fn gemini_4_argon_packaged_batch_prices_match_introductory_rates() {
        let entries: Vec<_> = load_pricing_entries()
            .into_iter()
            .filter(|entry| {
                entry.deployment_type == "Google AI"
                    && entry.model_name.starts_with("Gemini 4 Argon")
            })
            .collect();
        assert_eq!(entries.len(), 4);
        for entry in entries {
            assert_eq!(
                entry.batch_api_price, "1.00/0.05/5.00",
                "{}",
                entry.model_name
            );
        }
    }

    #[test]
    fn claude_5_5_and_sonnet_5_use_upstream_standard_pricing() {
        let rules: Vec<_> = load_pricing_rules()
            .into_iter()
            .filter(|rule| !rule.model_name.starts_with(MODELS_DEV_RULE_PREFIX))
            .collect();
        for (models, expected) in [
            (
                vec![
                    "claude-opus-5-5",
                    "Claude Opus 5.5",
                    "opus-5-5",
                    "claude-opus-5-5-1m · high",
                ],
                24.2,
            ),
            (
                vec![
                    "claude-opus-5-5-fast",
                    "Claude Opus 5.5-fast",
                    "claude-opus-5-5-fast · high",
                ],
                48.4,
            ),
            (
                vec![
                    "claude-sonnet-5-5",
                    "Claude Sonnet 5.5",
                    "claude-sonnet-5-5-1m · high",
                ],
                12.1,
            ),
            (
                vec![
                    "claude-sonnet-5",
                    "Claude Sonnet 5",
                    "claude-sonnet-5 · high",
                ],
                12.2,
            ),
            (vec!["opus-5", "claude-opus-5-1m · high"], 30.5),
        ] {
            for model in models {
                let cost = calculate_usage_cost(
                    &rules,
                    Some(model),
                    1_000_000,
                    1_000_000,
                    1_000_000,
                    0,
                    0,
                )
                .unwrap();
                assert!((cost - expected).abs() < 1e-9, "{model}: {cost}");
            }
        }
    }

    #[test]
    fn claude_haiku_5_5_context_tiers_use_packaged_pricing() {
        let rules = load_pricing_rules();
        for model_name in ["claude-haiku-5-5", "Claude Haiku 5.5", "claude-haiku-5.5"] {
            // Prompt includes both cache-write durations, but not output.
            for (input, cache_read, cache_5m, cache_1h, rate) in [
                (40_000, 30_000, 20_000, 9_999, 0.10),
                (40_000, 30_000, 20_000, 10_000, 0.10),
                (40_000, 30_000, 20_000, 10_001, 0.50),
                (100_001, 0, 0, 0, 0.50),
                (0, 100_001, 0, 0, 0.50),
                (0, 0, 100_001, 0, 0.50),
                (0, 0, 0, 100_001, 0.50),
            ] {
                let cost = calculate_usage_cost(
                    &rules,
                    Some(model_name),
                    input,
                    10_000,
                    cache_read,
                    cache_5m,
                    cache_1h,
                )
                .unwrap();
                let expected = (input as f64 * rate
                    + cache_read as f64 * rate * 0.1
                    + cache_5m as f64 * rate * 1.25
                    + cache_1h as f64 * rate * 2.0
                    + 10_000.0 * rate * 5.0)
                    / 1_000_000.0;
                assert!(
                    (cost - expected).abs() < 1e-9,
                    "{model_name}: {cost} != {expected}"
                );
            }
        }
    }

    #[test]
    fn zero_token_usage_without_model_costs_zero() {
        let cost = calculate_usage_cost(&[], None, 0, 0, 0, 0, 0).unwrap();
        assert_eq!(cost, 0.0);
    }

    #[test]
    fn token_usage_without_model_reports_missing_metadata() {
        let error = calculate_usage_cost(&[], None, 10, 2, 3, 0, 0).unwrap_err();
        assert_eq!(error, "缺少模型名稱，無法估算成本");
    }

    #[test]
    fn custom_pricing_preserves_omp_model_ids_and_provider_alias_tiers() {
        let source = serde_json::json!({
            "alpha": {"models": {
                "test-model": {"cost": {"input": 2.0, "output": 4.0}},
                "flat-model": {"cost": {"input": 4.0, "output": 8.0}}
            }},
            "beta": {"models": {"test-model": {"cost": {
                "input": 3.0, "output": 6.0, "cache_read": 1.0,
                "tiers": [
                    {"tier": {"type": "context", "size": 200_000}, "input": 6.0, "output": 12.0, "cache_read": 2.0}
                ]
            }}}}
        });
        let entries = models_dev_pricing_entries(&source);
        let overrides = crate::pricing_config::parse_overrides(
            "pricing:\n  models:\n    test-alias: beta/test-model\n    flat-model: {input: 1, output: 0}\n",
            std::path::Path::new("config.yaml"),
            &entries,
        );
        assert!(overrides.warnings.is_empty(), "{:?}", overrides.warnings);
        let prepared = PreparedPricingRules::from_entries(entries, overrides);
        let cost = |model, cache_read| {
            prepared
                .calculate_omp_usage_cost(Some(model), 200_000, 100_000, cache_read, 0, 0)
                .unwrap()
        };
        for (model, cache_read, expected) in [
            ("external/test-model", 0, 0.8),
            ("external/test-alias", 0, 1.2),
            ("external/test-alias:1017", 10_000, 2.42),
            ("external/flat-model", 0, 0.2),
        ] {
            let actual = cost(model, cache_read);
            assert!(
                (actual - expected).abs() < 1e-9,
                "{model}: {actual} != {expected}"
            );
        }
    }

    #[test]
    fn custom_pricing_flat_overrides_and_claude_alias_cache_writes() {
        let entries = load_pricing_entries()
            .into_iter()
            .filter(|entry| !entry.deployment_type.starts_with("models.dev "))
            .collect::<Vec<_>>();
        let overrides = crate::pricing_config::parse_overrides(
            "pricing:\n  models:\n    Grok 4.5: {input: 0.5, cache_input: 0.05, output: 1}\n    my-claude: Claude Opus 5.5-fast\n    extended: GPT-6.1 Terra\n",
            std::path::Path::new("config.yaml"),
            &entries,
        );
        assert!(overrides.warnings.is_empty(), "{:?}", overrides.warnings);
        let table = merge_pricing_entries(entries.clone(), overrides.entries.clone());
        assert_eq!(
            table
                .iter()
                .filter(|entry| parse_threshold_rule(&entry.model_name).0 == "grok45")
                .count(),
            1
        );
        let prepared = PreparedPricingRules::from_entries(entries, overrides);
        for (model, input, output, cache_5m, cache_1h, expected) in [
            ("Grok 4.5", 1_000_000, 1_000_000, 0, 0, 1.5),
            ("my-claude · low", 0, 0, 1_000_000, 1_000_000, 26.0),
            ("extended", 1_000_000, 0, 0, 0, 2.0),
        ] {
            let actual = prepared
                .calculate_cost(model, input, output, 0, cache_5m, cache_1h)
                .unwrap();
            assert!(
                (actual - expected).abs() < 1e-9,
                "{model}: {actual} != {expected}"
            );
        }
    }

    #[test]
    fn models_dev_prices_match_omp_model_ids_without_provider_match() {
        let source: Value = serde_json::json!({
            "vivgrid": {
                "models": {
                    "gpt-5.6-terra": {
                        "id": "gpt-5.6-terra",
                        "cost": { "input": 2.0, "output": 12.0, "cache_read": 0.2 }
                    }
                }
            }
        });

        let entries = models_dev_pricing_entries(&source);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].model_name, "vivgrid/gpt-5.6-terra");

        let cost = PreparedPricingRules::from_entries(entries, Default::default())
            .calculate_omp_usage_cost(
                Some("openai-codex/gpt-5.6-terra"),
                1_000_000,
                1_000_000,
                1_000_000,
                0,
                0,
            )
            .unwrap();
        assert!((cost - 14.2).abs() < f64::EPSILON);
    }

    #[test]
    fn models_dev_context_tiers_price_omp_usage_above_each_threshold() {
        let source = serde_json::json!({
            "openai": {"models": {"test-model": {"cost": {
                "input": 2.5, "output": 15.0, "cache_read": 0.25,
                "tiers": [
                    {"tier": {"type": "context", "size": 400_001}, "input": 8.0, "output": 30.0},
                    {"tier": {"type": "context", "size": 272_000}, "input": 5.0, "output": 22.5, "cache_read": 0.5},
                    {"tier": {"type": "context", "size": 300_000}, "input": -1.0, "output": 100.0},
                    {"tier": {"type": "other", "size": 300_000}, "input": 100.0, "output": 100.0}
                ]
            }}}}
        });
        let rules = PreparedPricingRules::from_entries(
            models_dev_pricing_entries(&source),
            Default::default(),
        );
        let model = Some("openai/test-model");
        let input = 200_000;
        let output = 500_000;
        for (cache_read, expected) in [
            (72_000, 8.018),
            (72_001, 12.286_000_5),
            (200_001, 12.350_000_5),
            (200_002, 18.200_016),
        ] {
            let cost = rules
                .calculate_omp_usage_cost(model, input, output, cache_read, 0, 0)
                .unwrap();
            assert!(
                (cost - expected).abs() < 1e-10,
                "cache_read={cache_read}: {cost} != {expected}"
            );
        }
        let cost = rules
            .calculate_usage_cost(model, input, output, 200_002, 0, 0)
            .unwrap();
        assert!((cost - 8.050_000_5).abs() < 1e-10);
    }

    #[test]
    fn models_dev_rules_do_not_partially_match_unqualified_models() {
        let rules = vec![
            PricingRule {
                model_name: "models.dev:openrouter/anthropic/claude-haiku-4-5".to_string(),
                input_price: 99.0,
                cache_input_price: 99.0,
                output_price: 99.0,
            },
            PricingRule {
                model_name: "claude-haiku".to_string(),
                input_price: 1.0,
                cache_input_price: 0.1,
                output_price: 5.0,
            },
        ];

        let cost = PreparedPricingRules::from_rules(rules)
            .calculate_usage_cost(Some("claude-haiku-4-5"), 1_000_000, 1_000_000, 0, 0, 0)
            .unwrap();
        assert!((cost - 6.0).abs() < f64::EPSILON);
    }

    #[test]
    fn pricing_entries_keep_distinct_packaged_deployments() {
        let deployments: Vec<_> = load_pricing_entries()
            .into_iter()
            .filter(|entry| entry.model_name.eq_ignore_ascii_case("gpt-5.4-mini"))
            .map(|entry| entry.deployment_type)
            .collect();

        assert!(deployments.iter().any(|deployment| deployment == "Global"));
        assert!(deployments.iter().any(|deployment| deployment == "Cursor"));
    }
    #[test]
    fn copilot_cli_cost_uses_non_cached_input() {
        let rules = [PricingRule {
            model_name: "MAI-Code-1-Flash".to_string(),
            input_price: 0.75,
            cache_input_price: 0.075,
            output_price: 4.50,
        }];

        let cost = calculate_usage_cost(
            &rules,
            Some("mai-code-1-flash-picker · medium"),
            42_530,
            1_370,
            401_024,
            0,
            0,
        )
        .unwrap();

        assert!((cost - 0.068_139_3).abs() < f64::EPSILON);
    }

    #[test]
    fn claude_opus_5_variants_use_packaged_pricing() {
        let rules = load_pricing_rules();

        for model_name in [
            "claude-opus-5",
            "Claude Opus 5",
            "claude-opus-5-1m · high",
            "opus-5",
        ] {
            let cost = calculate_usage_cost(
                &rules,
                Some(model_name),
                1_000_000,
                1_000_000,
                1_000_000,
                0,
                0,
            )
            .unwrap();

            assert!(
                (cost - 30.5).abs() < 1e-9,
                "unexpected Opus 5 cost for {model_name}: {cost}"
            );
        }
    }

    #[test]
    fn gpt_6_2_models_use_packaged_pricing_at_prompt_threshold() {
        let rules: Vec<_> = load_pricing_rules()
            .into_iter()
            .filter(|rule| !rule.model_name.starts_with(MODELS_DEV_RULE_PREFIX))
            .collect();
        for (model, short, long) in [
            ("gpt-6.2-sol", (2.0, 0.10, 10.0), (4.0, 0.20, 15.0)),
            ("gpt-6.2-astra", (8.0, 0.40, 40.0), (16.0, 0.80, 60.0)),
        ] {
            for (cache, (input_rate, cache_rate, output_rate)) in
                [(172_000, short), (172_001, long)]
            {
                let cost = calculate_cost(&rules, model, 100_000, 50_000, cache, 0, 0).unwrap();
                let expected =
                    (100_000.0 * input_rate + cache as f64 * cache_rate + 50_000.0 * output_rate)
                        / 1_000_000.0;
                assert!(
                    (cost - expected).abs() < 1e-9,
                    "{model}: {cost} != {expected}"
                );
            }
        }
    }

    #[test]
    fn gpt_6_3_astra_uses_packaged_pricing_at_prompt_boundary() {
        let rules: Vec<_> = load_pricing_rules()
            .into_iter()
            .filter(|rule| !rule.model_name.starts_with(MODELS_DEV_RULE_PREFIX))
            .collect();
        for (cache, expected) in [(172_000, 4.8688), (172_001, 7.737_600_8)] {
            let cost =
                calculate_usage_cost(&rules, Some("gpt-6.3-astra"), 100_000, 100_000, cache, 0, 0)
                    .unwrap();
            assert!((cost - expected).abs() < 1e-9, "cache={cache}, cost={cost}");
        }
    }

    #[test]
    fn gpt_6_1_models_use_packaged_pricing_at_prompt_boundaries() {
        let rules: Vec<_> = load_pricing_rules()
            .into_iter()
            .filter(|rule| !rule.model_name.starts_with(MODELS_DEV_RULE_PREFIX))
            .collect();

        for model_name in [
            "gpt-6.1-sol",
            "GPT-6.1 Sol",
            "GPT-6.1-Sol",
            "openai-codex/gpt-6.1-sol · high",
            "gpt-6.1-terra",
            "GPT-6.1 Terra",
            "GPT-6.1-Terra",
            "openai-codex/gpt-6.1-terra · high",
        ] {
            for (input, output, cache_read, expected) in [
                (100_000, 100_000, 100_000, 1.21),
                (272_000, 100_000, 0, 1.544),
                (272_001, 100_000, 0, 2.588_004),
                (100_000, 100_000, 172_000, 1.217_2),
                (100_000, 100_000, 172_001, 1.934_400_2),
                (0, 100_000, 272_000, 1.027_2),
                (0, 100_000, 272_001, 1.554_400_2),
                (300_000, 50_000, 0, 1.95),
            ] {
                let expected = if model_name.to_ascii_lowercase().contains("terra") {
                    expected / 2.0
                } else {
                    expected
                };
                let cost =
                    calculate_usage_cost(&rules, Some(model_name), input, output, cache_read, 0, 0)
                        .unwrap();
                assert!(
                    (cost - expected).abs() < 1e-9,
                    "unexpected GPT-6.1 cost for {model_name}, input={input}, \
                     output={output}, cache_read={cache_read}: {cost}, expected {expected}"
                );
            }
        }
    }

    #[test]
    fn gpt_6_1_packaged_entries_include_global_and_cursor_rates() {
        let entries: Vec<_> = load_pricing_entries()
            .into_iter()
            .filter(|entry| {
                matches!(entry.deployment_type.as_str(), "Global" | "Cursor")
                    && entry.model_name.to_ascii_lowercase().contains("gpt-6.1")
            })
            .collect();
        assert_eq!(entries.len(), 8);

        for (name, deployment, input, cache, output, batch) in [
            (
                "GPT-6.1 Sol (<272k)",
                "Global",
                2.0,
                0.1,
                10.0,
                "1.00/0.05/5.00",
            ),
            (
                "GPT-6.1 Sol (>272k)",
                "Global",
                4.0,
                0.2,
                15.0,
                "2.00/0.10/7.50",
            ),
            ("GPT-6.1 Sol", "Global", 2.0, 0.1, 10.0, "1.00/0.05/5.00"),
            ("gpt-6.1-sol", "Cursor", 2.0, 0.1, 10.0, "N/A"),
            (
                "GPT-6.1 Terra (<272k)",
                "Global",
                1.0,
                0.05,
                5.0,
                "0.50/0.025/2.50",
            ),
            (
                "GPT-6.1 Terra (>272k)",
                "Global",
                2.0,
                0.1,
                7.5,
                "1.00/0.05/3.75",
            ),
            ("GPT-6.1 Terra", "Global", 1.0, 0.05, 5.0, "0.50/0.025/2.50"),
            ("gpt-6.1-terra", "Cursor", 1.0, 0.05, 5.0, "N/A"),
        ] {
            let entry = entries
                .iter()
                .find(|entry| entry.model_name == name && entry.deployment_type == deployment)
                .unwrap();
            assert_eq!(entry.input_price, input);
            assert_eq!(entry.cache_input_price, cache);
            assert_eq!(entry.output_price, output);
            assert_eq!(entry.batch_api_price, batch);
        }
    }

    #[test]
    fn latest_gpt_6_and_claude_opus_5_5_models_use_packaged_pricing() {
        let rules = load_pricing_rules();

        for model_name in ["gpt-6-sol", "GPT-6 Sol", "openai/gpt-6-sol · high"] {
            let short_context_cost =
                calculate_usage_cost(&rules, Some(model_name), 100_000, 100_000, 100_000, 0, 0)
                    .unwrap();
            assert!(
                (short_context_cost - 1.22).abs() < 1e-9,
                "unexpected GPT-6 Sol short-context cost for {model_name}: {short_context_cost}"
            );

            let long_context_cost =
                calculate_usage_cost(&rules, Some(model_name), 300_000, 50_000, 0, 0, 0).unwrap();
            assert!(
                (long_context_cost - 1.95).abs() < 1e-9,
                "unexpected GPT-6 Sol long-context cost for {model_name}: {long_context_cost}"
            );
        }

        for model_name in ["gpt-6-luna", "GPT-6 Luna", "openai/gpt-6-luna · high"] {
            let short_context_cost =
                calculate_usage_cost(&rules, Some(model_name), 100_000, 100_000, 100_000, 0, 0)
                    .unwrap();
            assert!(
                (short_context_cost - 0.061).abs() < 1e-9,
                "unexpected GPT-6 Luna short-context cost for {model_name}: {short_context_cost}"
            );

            let long_context_cost =
                calculate_usage_cost(&rules, Some(model_name), 300_000, 50_000, 0, 0, 0).unwrap();
            assert!(
                (long_context_cost - 0.0975).abs() < 1e-9,
                "unexpected GPT-6 Luna long-context cost for {model_name}: {long_context_cost}"
            );
        }

        for model_name in ["gpt-6-terra", "GPT-6 Terra", "gpt-terra-latest"] {
            let cost = calculate_usage_cost(
                &rules,
                Some(model_name),
                1_000_000,
                1_000_000,
                1_000_000,
                0,
                0,
            )
            .unwrap();
            assert!(
                (cost - 14.2).abs() < 1e-9,
                "unexpected GPT Terra cost for {model_name}: {cost}"
            );
        }

        for model_name in [
            "claude-opus-5.5",
            "Claude Opus 5.5",
            "anthropic/claude-opus-5-5 · high",
        ] {
            let short_context_cost =
                calculate_usage_cost(&rules, Some(model_name), 100_000, 100_000, 100_000, 0, 0)
                    .unwrap();
            assert!(
                (short_context_cost - 2.42).abs() < 1e-9,
                "unexpected Claude Opus 5.5 short-context cost for {model_name}: {short_context_cost}"
            );

            let long_context_cost =
                calculate_usage_cost(&rules, Some(model_name), 300_000, 50_000, 0, 0, 0).unwrap();
            assert!(
                (long_context_cost - 2.2).abs() < 1e-9,
                "unexpected Claude Opus 5.5 long-context cost for {model_name}: {long_context_cost}"
            );
        }
    }

    #[test]
    fn glm_5_3_flash_uses_packaged_pricing() {
        let rules = load_pricing_rules();

        for model_name in ["glm-5.3-flash", "glm-5.3-flash:cloud", "GLM-5.3-Flash"] {
            let cost =
                calculate_usage_cost(&rules, Some(model_name), 1_000_000, 0, 1_000_000, 0, 0)
                    .unwrap();

            assert!(
                (cost - 0.18).abs() < 1e-9,
                "unexpected glm-5.3-flash cost for {model_name}: {cost}"
            );
        }
    }

    #[test]
    fn deepseek_v4_1_flash_uses_packaged_pricing() {
        let rules: Vec<_> = load_pricing_rules()
            .into_iter()
            .filter(|rule| !rule.model_name.starts_with(MODELS_DEV_RULE_PREFIX))
            .collect();

        for model_name in [
            "deepseek-v4.1-flash",
            "DeepSeek-V4.1-Flash",
            "deepseek-v4.1-flash:cloud",
            "deepseek-flash",
            "deepseek/deepseek-flash",
            "deepseek-v4.1-flash-1017",
            "DeepSeek-V4.1-Flash-1017",
            "deepseek-v4-flash",
            "deepseek-v4-flash-vision-exp",
        ] {
            let cost = calculate_usage_cost(
                &rules,
                Some(model_name),
                1_000_000,
                1_000_000,
                1_000_000,
                0,
                0,
            )
            .unwrap_or_else(|error| panic!("{model_name} should have a pricing rule: {error}"));

            // Peak input 0.30 + cache read 0.006 + output 1.20 = 1.506.
            assert!(
                (cost - 1.506).abs() < 1e-12,
                "unexpected DeepSeek V4.1-Flash cost for {model_name}: {cost}"
            );
        }
    }

    #[test]
    fn gpt_6_astra_context_tiers_use_packaged_pricing() {
        let rules = load_pricing_rules();

        // 1. Short context (prompt tokens <= 272k): $10.00 / $1.00 / $50.00 per 1M tokens
        for model_name in [
            "GPT-6 Astra",
            "GPT-6 Astra (<272k)",
            "gpt-6-astra",
            "GPT-6-Astra",
        ] {
            let cost =
                calculate_usage_cost(&rules, Some(model_name), 100_000, 50_000, 100_000, 0, 0)
                    .unwrap();

            let expected = (100_000.0 / 1_000_000.0) * 10.00
                + (100_000.0 / 1_000_000.0) * 1.00
                + (50_000.0 / 1_000_000.0) * 50.00;
            assert!(
                (cost - expected).abs() < 1e-9,
                "unexpected short-context cost for {model_name}: {cost}"
            );
        }

        // 2. Long context (prompt tokens > 272k): $20.00 / $2.00 / $75.00 per 1M tokens
        for model_name in [
            "GPT-6 Astra",
            "GPT-6 Astra (>272k)",
            "gpt-6-astra",
            "GPT-6-Astra",
        ] {
            let cost =
                calculate_usage_cost(&rules, Some(model_name), 300_000, 50_000, 0, 0, 0).unwrap();

            let expected = (300_000.0 / 1_000_000.0) * 20.00 + (50_000.0 / 1_000_000.0) * 75.00;
            assert!(
                (cost - expected).abs() < 1e-9,
                "unexpected long-context cost for {model_name}: {cost}"
            );
        }

        // 3. Regression test for session 01a074ab-f530-7cf1-b65f-d2e52a330258 turn 518
        // input: 1,021, output: 1,388, cache_read: 197,760 -> prompt = 198,781 tokens (<= 272k)
        let turn_518_cost =
            calculate_usage_cost(&rules, Some("gpt-6-astra"), 1_021, 1_388, 197_760, 0, 0)
                .expect("gpt-6-astra turn 518 cost should calculate successfully");
        let expected_turn_518 = (1_021.0 / 1_000_000.0) * 10.00
            + (197_760.0 / 1_000_000.0) * 1.00
            + (1_388.0 / 1_000_000.0) * 50.00;
        assert!((turn_518_cost - expected_turn_518).abs() < 1e-9);
    }

    #[test]
    fn upstream_v162_corrected_packaged_rates() {
        let rules: Vec<_> = load_pricing_rules()
            .into_iter()
            .filter(|rule| !rule.model_name.starts_with(MODELS_DEV_RULE_PREFIX))
            .collect();
        for (model, input, cache_read, output) in [
            ("gpt-5.6-sol", 4.0, 0.4, 20.0),
            ("gpt-5.6-terra", 2.0, 0.2, 12.0),
            ("gpt-5.6-luna", 0.2, 0.02, 1.2),
            ("GPT-5.4-mini", 0.75, 0.075, 4.5),
            ("gemini-3-flash-preview", 0.5, 0.05, 3.0),
        ] {
            for (tokens, expected) in [
                ((1_000_000, 0, 0), input),
                ((0, 0, 1_000_000), cache_read),
                ((0, 1_000_000, 0), output),
            ] {
                let cost =
                    calculate_usage_cost(&rules, Some(model), tokens.0, tokens.1, tokens.2, 0, 0)
                        .unwrap();
                assert!((cost - expected).abs() < 1e-9, "{model}: {cost}");
            }
        }
    }

    #[test]
    fn gpt_daybreak_blue_uses_packaged_pricing() {
        let rules = load_pricing_rules();

        // Identical to gpt-5.6-sol: input 4.00, cache_read 0.40, output 20.00
        for model_name in [
            "gpt-daybreak-blue-latest",
            "gpt-daybreak-blue",
            "GPT-Daybreak-Blue-Latest",
            "GPT-Daybreak-Blue",
        ] {
            let cost = calculate_usage_cost(
                &rules,
                Some(model_name),
                1_000_000,
                1_000_000,
                1_000_000,
                0,
                0,
            )
            .unwrap();

            // 4.00 + 0.40 + 20.00 = 24.40
            assert!(
                (cost - 24.4).abs() < 1e-9,
                "unexpected cost for {model_name}: {cost}"
            );
        }

        // Regression test for session 01a06d15-a222-7bc2-9c0b-19ec24de2c80 turn 6
        // input: 227, output: 180, cache_read: 42,886
        let turn_6_cost = calculate_usage_cost(
            &rules,
            Some("gpt-daybreak-blue-latest"),
            227,
            180,
            42_886,
            0,
            0,
        )
        .expect("gpt-daybreak-blue-latest turn 6 cost should calculate successfully");
        let expected_turn_6 = (227.0 / 1_000_000.0) * 4.00
            + (42_886.0 / 1_000_000.0) * 0.40
            + (180.0 / 1_000_000.0) * 20.00;
        assert!((turn_6_cost - expected_turn_6).abs() < 1e-9);
    }

    #[test]
    fn gpt_reserve_matches_gpt_5_6_luna_packaged_pricing() {
        let rules = load_pricing_rules();

        // gpt-reserve is an alias of gpt-5.6-luna: input 0.20, cache read 0.02, output 1.20
        let luna = calculate_usage_cost(
            &rules,
            Some("gpt-5.6-luna"),
            1_000_000,
            1_000_000,
            1_000_000,
            0,
            0,
        )
        .expect("gpt-5.6-luna should have a pricing rule");

        for model_name in ["gpt-reserve", "GPT-Reserve", "gpt-reserve · high"] {
            let cost = calculate_usage_cost(
                &rules,
                Some(model_name),
                1_000_000,
                1_000_000,
                1_000_000,
                0,
                0,
            )
            .unwrap_or_else(|error| panic!("{model_name} should have a pricing rule: {error}"));

            assert!(
                (cost - luna).abs() < 1e-9,
                "unexpected gpt-reserve cost for {model_name}: {cost}"
            );
        }

        // Regression test for session 01a074ab-f530-7cf1-b65f-d2e52a330258 turn 951
        let turn_951_cost =
            calculate_usage_cost(&rules, Some("gpt-reserve"), 1_021, 1_388, 197_760, 0, 0)
                .expect("gpt-reserve turn 951 cost should calculate successfully");
        let expected_turn_951 = (1_021.0 / 1_000_000.0) * 0.20
            + (197_760.0 / 1_000_000.0) * 0.02
            + (1_388.0 / 1_000_000.0) * 1.20;
        assert!((turn_951_cost - expected_turn_951).abs() < 1e-9);
    }

    #[test]
    fn mai_code_1_1_flash_resolves_pricing_from_csv() {
        let rules = load_pricing_rules();

        for model_name in [
            "mai-code-1.1-flash",
            "MAI-Code-1.1-Flash",
            "mai-code-1.1-flash-picker · medium",
        ] {
            let cost = calculate_usage_cost(
                &rules,
                Some(model_name),
                1_000_000,
                1_000_000,
                1_000_000,
                0,
                0,
            )
            .unwrap_or_else(|error| panic!("{model_name} should have a pricing rule: {error}"));

            // input 0.75 + cache read 0.075 + output 4.50 = 5.325
            assert!(
                (cost - 5.325).abs() < 1e-9,
                "unexpected MAI-Code-1.1-Flash cost for {model_name}: {cost}"
            );
        }

        // The 1.1 rule must not shadow the 1.0 rule (or vice versa).
        let flash_1 =
            calculate_usage_cost(&rules, Some("mai-code-1-flash"), 1_000_000, 0, 0, 0, 0).unwrap();
        assert!((flash_1 - 0.75).abs() < 1e-9);
    }

    #[test]
    fn gemini_3_8_flash_thinking_levels_use_packaged_pricing() {
        let rules = load_pricing_rules();

        for model_name in [
            "Gemini 3.8 Flash",
            "Gemini 3.8 Flash (Medium)",
            "Gemini 3.8 Flash (High)",
            "Gemini 3.8 Flash (Low)",
            "gemini-3.8-flash",
        ] {
            let cost = calculate_usage_cost(
                &rules,
                Some(model_name),
                1_000_000,
                1_000_000,
                1_000_000,
                0,
                0,
            )
            .unwrap();

            assert!(
                (cost - 9.15).abs() < 1e-9,
                "unexpected Gemini 3.8 Flash cost for {model_name}: {cost}"
            );
        }

        let turn_306_cost = calculate_usage_cost(
            &rules,
            Some("Gemini 3.8 Flash (High)"),
            142_420,
            76_059,
            129_867,
            0,
            0,
        )
        .expect("Gemini 3.8 Flash (High) turn 306 cost should calculate successfully");
        let expected = (142_420.0 / 1_000_000.0) * 1.50
            + (129_867.0 / 1_000_000.0) * 0.15
            + (76_059.0 / 1_000_000.0) * 7.50;
        assert!((turn_306_cost - expected).abs() < 1e-9);
    }

    #[test]
    fn gemini_3_7_flash_thinking_levels_use_packaged_pricing() {
        let rules = load_pricing_rules();

        for model_name in ["Gemini 3.7 Flash (High)", "Gemini 3.7 Flash (Low)"] {
            let cost = calculate_usage_cost(
                &rules,
                Some(model_name),
                1_000_000,
                1_000_000,
                1_000_000,
                0,
                0,
            )
            .unwrap();

            assert!(
                (cost - 9.15).abs() < 1e-9,
                "unexpected Gemini 3.7 Flash cost for {model_name}: {cost}"
            );
        }
    }

    #[test]
    fn gemini_3_6_flash_thinking_levels_use_packaged_pricing() {
        let rules = load_pricing_rules();

        for model_name in ["Gemini 3.6 Flash (High)", "Gemini 3.6 Flash (Low)"] {
            let cost = calculate_usage_cost(
                &rules,
                Some(model_name),
                1_000_000,
                1_000_000,
                1_000_000,
                0,
                0,
            )
            .unwrap();

            assert!(
                (cost - 9.15).abs() < 1e-9,
                "unexpected Gemini 3.6 Flash cost for {model_name}: {cost}"
            );
        }
    }

    #[test]
    fn cache_writes_use_official_ttl_multipliers() {
        let rules = [PricingRule {
            model_name: "Claude Fable 5".to_string(),
            input_price: 10.0,
            cache_input_price: 1.0,
            output_price: 50.0,
        }];

        let cost = calculate_usage_cost(
            &rules,
            Some("claude-fable-5"),
            1_000_000,
            1_000_000,
            1_000_000,
            1_000_000,
            1_000_000,
        )
        .unwrap();

        assert!((cost - 93.5).abs() < 1e-9);
    }

    #[test]
    fn cache_write_ttl_fields_do_not_change_non_claude_cost() {
        let rules = [PricingRule {
            model_name: "GPT-5".to_string(),
            input_price: 2.0,
            cache_input_price: 0.2,
            output_price: 8.0,
        }];

        let cost = calculate_usage_cost(
            &rules,
            Some("gpt-5"),
            1_000_000,
            1_000_000,
            1_000_000,
            1_000_000,
            1_000_000,
        )
        .unwrap();

        assert!((cost - 10.2).abs() < 1e-9);
    }

    fn gemini_pro_rules() -> Vec<PricingRule> {
        vec![
            PricingRule {
                model_name: "Gemini 3.1 Pro (Low) (<200k)".to_string(),
                input_price: 2.00,
                cache_input_price: 0.20,
                output_price: 12.00,
            },
            PricingRule {
                model_name: "Gemini 3.1 Pro (Low) (>200k)".to_string(),
                input_price: 4.00,
                cache_input_price: 0.40,
                output_price: 18.00,
            },
            PricingRule {
                model_name: "Gemini 3.1 Pro (Low)".to_string(),
                input_price: 2.00,
                cache_input_price: 0.20,
                output_price: 12.00,
            },
        ]
    }

    #[test]
    fn parse_threshold_rule_supports_variable_boundaries_and_legacy_suffix() {
        let (short_base, short) = parse_threshold_rule("Gemini 3.1 Pro (Low) (< 200K)");
        assert_eq!(short_base, "gemini31prolow");
        assert_eq!(
            short,
            Some(ThresholdRule {
                is_greater: false,
                threshold_tokens: 200_000,
            })
        );

        let (long_base, long) = parse_threshold_rule("GPT-5.5 (>272k context length)");
        assert_eq!(long_base, "gpt55");
        assert_eq!(
            long,
            Some(ThresholdRule {
                is_greater: true,
                threshold_tokens: 272_000,
            })
        );
    }

    #[test]
    fn threshold_uses_prompt_tokens_without_counting_output() {
        let rules = gemini_pro_rules();

        // A 190k prompt remains in the short tier even with a 20k response.
        let cost =
            calculate_cost(&rules, "Gemini 3.1 Pro (Low)", 190_000, 20_000, 0, 0, 0).unwrap();
        let expected = (190_000.0 / 1_000_000.0) * 2.00 + (20_000.0 / 1_000_000.0) * 12.00;
        assert!((cost - expected).abs() < 1e-12);
    }

    #[test]
    fn cache_read_tokens_count_toward_prompt_threshold() {
        let rules = gemini_pro_rules();

        // 190k input + 11k cached prompt = 201k, so the long tier applies.
        let cost = calculate_cost(
            &rules,
            "Gemini 3.1 Pro (Low)",
            190_000,
            20_000,
            11_000,
            0,
            0,
        )
        .unwrap();
        let expected = (190_000.0 / 1_000_000.0) * 4.00
            + (11_000.0 / 1_000_000.0) * 0.40
            + (20_000.0 / 1_000_000.0) * 18.00;
        assert!((cost - expected).abs() < 1e-12);
    }

    #[test]
    fn threshold_boundary_uses_short_tier() {
        let rules = gemini_pro_rules();

        // Exactly 200k prompt tokens remains in the <=200k tier.
        let cost =
            calculate_cost(&rules, "Gemini 3.1 Pro (Low)", 200_000, 20_000, 0, 0, 0).unwrap();
        let expected = (200_000.0 / 1_000_000.0) * 2.00 + (20_000.0 / 1_000_000.0) * 12.00;
        assert!((cost - expected).abs() < 1e-12);
    }

    #[test]
    fn threshold_rule_wins_when_default_is_listed_first() {
        let rules = [
            PricingRule {
                model_name: "GPT-5.5".to_string(),
                input_price: 5.00,
                cache_input_price: 0.50,
                output_price: 30.00,
            },
            PricingRule {
                model_name: "GPT-5.5 (>272k context length)".to_string(),
                input_price: 10.00,
                cache_input_price: 1.00,
                output_price: 45.00,
            },
            PricingRule {
                model_name: "GPT-5.5 (<272k context length)".to_string(),
                input_price: 5.00,
                cache_input_price: 0.50,
                output_price: 30.00,
            },
        ];

        let short = calculate_cost(&rules, "GPT-5.5", 100_000, 20_000, 0, 0, 0).unwrap();
        let short_expected = (100_000.0 / 1_000_000.0) * 5.00 + (20_000.0 / 1_000_000.0) * 30.00;
        assert!((short - short_expected).abs() < 1e-12);

        let long = calculate_cost(&rules, "GPT-5.5", 300_000, 20_000, 0, 0, 0).unwrap();
        let long_expected = (300_000.0 / 1_000_000.0) * 10.00 + (20_000.0 / 1_000_000.0) * 45.00;
        assert!((long - long_expected).abs() < 1e-12);
    }

    #[test]
    fn contains_fallback_prefers_the_most_specific_model_base() {
        let rules = [
            PricingRule {
                model_name: "GPT-5.4 (<272k)".to_string(),
                input_price: 2.50,
                cache_input_price: 0.25,
                output_price: 15.00,
            },
            PricingRule {
                model_name: "GPT-5.4-mini".to_string(),
                input_price: 0.75,
                cache_input_price: 0.08,
                output_price: 4.50,
            },
        ];

        let cost = calculate_cost(&rules, "GPT-5.4-mini-picker", 100_000, 0, 0, 0, 0).unwrap();

        assert!((cost - 0.075).abs() < 1e-12);
    }

    #[test]
    fn packaged_gemini_pricing_uses_standard_cache_rates() {
        let rules = load_pricing_rules();

        let short_context =
            calculate_cost(&rules, "Gemini 3.1 Pro (Low)", 100_000, 0, 100_000, 0, 0).unwrap();
        assert!((short_context - 0.22).abs() < 1e-12);

        let long_context =
            calculate_cost(&rules, "Gemini 3.1 Pro (Low)", 201_000, 0, 0, 0, 0).unwrap();
        assert!((long_context - 0.804).abs() < 1e-12);
    }

    #[test]
    fn packaged_grok_build_01_pricing_is_distinct_from_grok_45() {
        let rules = load_pricing_rules();

        let short_context =
            calculate_usage_cost(&rules, Some("grok-build-0.1"), 100_000, 0, 100_000, 0, 0)
                .unwrap();
        let long_context =
            calculate_usage_cost(&rules, Some("grok-build-0.1"), 201_000, 0, 0, 0, 0).unwrap();
        let grok_45 =
            calculate_usage_cost(&rules, Some("grok-4.5"), 100_000, 0, 100_000, 0, 0).unwrap();

        assert!((short_context - 0.12).abs() < 1e-12);
        assert!((long_context - 0.402).abs() < 1e-12);
        assert!((grok_45 - 0.23).abs() < 1e-12);
    }

    #[test]
    fn packaged_grok_46_pricing_uses_context_tiers_for_each_reasoning_effort() {
        let rules = load_pricing_rules();

        for model_name in [
            "grok-4.6",
            "Grok 4.6 (Low)",
            "Grok 4.6 (Medium)",
            "Grok 4.6 (High)",
        ] {
            let short_context =
                calculate_usage_cost(&rules, Some(model_name), 100_000, 1_000_000, 100_000, 0, 0)
                    .unwrap();
            let long_context =
                calculate_usage_cost(&rules, Some(model_name), 201_000, 1_000_000, 0, 0, 0)
                    .unwrap();

            assert!(
                (short_context - 6.25).abs() < 1e-12,
                "unexpected short-context cost for {model_name}: {short_context}"
            );
            assert!(
                (long_context - 12.804).abs() < 1e-12,
                "unexpected long-context cost for {model_name}: {long_context}"
            );
        }
    }

    #[test]
    fn packaged_grok_47_pricing_uses_context_tiers_and_fast_mode_multiplier() {
        let rules = load_pricing_rules();

        for model_name in [
            "grok-4.7",
            "Grok 4.7 (Low)",
            "Grok 4.7 (Medium)",
            "Grok 4.7 (High)",
            "Grok 4.7 (Extra High)",
        ] {
            let short_context =
                calculate_usage_cost(&rules, Some(model_name), 100_000, 1_000_000, 100_000, 0, 0)
                    .unwrap();
            let long_context =
                calculate_usage_cost(&rules, Some(model_name), 201_000, 1_000_000, 0, 0, 0)
                    .unwrap();

            assert!(
                (short_context - 6.25).abs() < 1e-12,
                "unexpected short-context cost for {model_name}: {short_context}"
            );
            assert!(
                (long_context - 12.804).abs() < 1e-12,
                "unexpected long-context cost for {model_name}: {long_context}"
            );
        }

        for model_name in [
            "grok-4.7-fast",
            "Grok 4.7 Fast",
            "Grok 4.7 Fast (Extra High)",
        ] {
            let short_context =
                calculate_usage_cost(&rules, Some(model_name), 100_000, 1_000_000, 100_000, 0, 0)
                    .unwrap();
            let long_context =
                calculate_usage_cost(&rules, Some(model_name), 201_000, 1_000_000, 0, 0, 0)
                    .unwrap();

            assert!(
                (short_context - 12.5).abs() < 1e-12,
                "unexpected short-context fast cost for {model_name}: {short_context}"
            );
            assert!(
                (long_context - 25.608).abs() < 1e-12,
                "unexpected long-context fast cost for {model_name}: {long_context}"
            );
        }
    }

    #[test]
    fn kimi_k3_resolves_pricing_from_csv() {
        let rules = load_pricing_rules();

        let cost = calculate_usage_cost(&rules, Some("kimi-k3"), 1_000_000, 1_000_000, 0, 0, 0)
            .expect("kimi-k3 should have a pricing rule");
        // input 3.00 + output 15.00 = 18.00
        assert!((cost - 18.0).abs() < 1e-12);
    }

    #[test]
    fn composer_2_5_speed_tiers_resolve_distinct_pricing_from_csv() {
        let rules = load_pricing_rules();

        let standard = calculate_usage_cost(
            &rules,
            Some("composer-2.5"),
            1_000_000,
            1_000_000,
            1_000_000,
            0,
            0,
        )
        .expect("composer-2.5 should have a pricing rule");
        // input 0.50 + cache read 0.20 + output 2.50 = 3.20
        assert!((standard - 3.2).abs() < 1e-12);

        let fast = calculate_usage_cost(
            &rules,
            Some("composer-2.5-fast"),
            1_000_000,
            1_000_000,
            1_000_000,
            0,
            0,
        )
        .expect("composer-2.5-fast should have a pricing rule");
        // input 3.00 + cache read 0.50 + output 15.00 = 18.50
        assert!((fast - 18.5).abs() < 1e-12);
    }

    #[test]
    fn muse_spark_open_resolves_ollama_pricing_from_csv() {
        let rules = load_prepared_pricing_rules();

        for model_name in ["muse-spark-open", "muse-spark-open:cloud"] {
            for (input, output, cache_read, expected) in [
                (1_000_000, 0, 0, 1.25),
                (0, 0, 1_000_000, 0.15),
                (0, 1_000_000, 0, 4.25),
                (1_000_000, 1_000_000, 1_000_000, 5.65),
            ] {
                let cost = rules
                    .calculate_cost(model_name, input, output, cache_read, 0, 0)
                    .expect("Muse Spark Open should have an Ollama pricing rule");
                assert!(
                    (cost - expected).abs() < 1e-12,
                    "unexpected cost for {model_name}: {cost}, expected {expected}"
                );
            }
        }
    }

    #[test]
    fn muse_spark_1_3_and_contributor_resolve_pricing_from_csv() {
        let rules = load_pricing_rules();

        let standard = calculate_usage_cost(
            &rules,
            Some("muse-spark-1.3"),
            1_000_000,
            1_000_000,
            1_000_000,
            0,
            0,
        )
        .expect("muse-spark-1.3 should have a pricing rule");
        // input 1.25 + cache read 0.15 + output 4.25 = 5.65
        assert!((standard - 5.65).abs() < 1e-12);

        let contributor = calculate_usage_cost(
            &rules,
            Some("muse-spark-1.3-contributor"),
            1_000_000,
            1_000_000,
            1_000_000,
            0,
            0,
        )
        .expect("muse-spark-1.3-contributor should have a pricing rule");
        // input 0.10 + cache read 0.002 + output 0.20 = 0.302
        assert!((contributor - 0.302).abs() < 1e-12);

        let standard_12 = calculate_usage_cost(
            &rules,
            Some("muse-spark-1.2"),
            1_000_000,
            1_000_000,
            1_000_000,
            0,
            0,
        )
        .expect("muse-spark-1.2 should have a pricing rule");
        assert!((standard_12 - 5.65).abs() < 1e-12);

        let contributor_12 = calculate_usage_cost(
            &rules,
            Some("muse-spark-1.2-contributor"),
            1_000_000,
            1_000_000,
            1_000_000,
            0,
            0,
        )
        .expect("muse-spark-1.2-contributor should have a pricing rule");
        assert!((contributor_12 - 0.302).abs() < 1e-12);
    }
}
