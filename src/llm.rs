//! OPTIONAL LLM assist (default OFF). Fully local operation never needs this.
//! Provider registry covering 7 OpenAI-compatible endpoints, selectable via CLI.
//! All use POST {base}/chat/completions with Bearer auth.
//!
//! Env overrides (resolution order):
//!   Generic (highest priority): LLM_BASE_URL, LLM_MODEL
//!   Per-provider: {ID_UPPER_SNAKE}_BASE_URL, {ID_UPPER_SNAKE}_MODEL
//!   Table defaults (lowest)
//!
//! NOTE (ToS): Token/coding plan keys are licensed for interactive agent use only;
//! unattended/production runs should prefer payg providers (bailian-payg, deepseek,
//! mimo-payg, bigmodel-payg). See docs/inbox.md.

use anyhow::{bail, Context, Result};
use serde_json::json;

struct Provider {
    id: &'static str,
    base_url: &'static str,
    key_env_vars: &'static [&'static str],
    default_model: &'static str,
}

const PROVIDERS: &[Provider] = &[
    Provider {
        id: "bailian-token",
        base_url: "https://token-plan.cn-beijing.maas.aliyuncs.com/compatible-mode/v1",
        key_env_vars: &["BAILIAN_API_KEY", "Qwen_Dec_2026"],
        default_model: "qwen3.8-flash",
    },
    Provider {
        id: "bailian-payg",
        base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1",
        key_env_vars: &["DASHSCOPE_API_KEY", "BAILIAN_API_KEY"],
        default_model: "qwen3.8-flash",
    },
    Provider {
        id: "deepseek",
        base_url: "https://api.deepseek.com/v1",
        key_env_vars: &["DEEPSEEK_API_KEY"],
        default_model: "deepseek-chat",
    },
    Provider {
        id: "mimo-payg",
        base_url: "https://api.xiaomimimo.com/v1",
        key_env_vars: &["MIMO_API_KEY"],
        default_model: "mimo-v2.6-flash",
    },
    Provider {
        id: "mimo-token",
        base_url: "https://token-plan-cn.xiaomimimo.com/v1",
        key_env_vars: &["MIMO_TOKEN_PLAN_API_KEY"],
        default_model: "mimo-v2.6-flash",
    },
    Provider {
        id: "glm-coding",
        base_url: "https://open.bigmodel.cn/api/coding/paas/v4",
        key_env_vars: &["GLM_API_KEY"],
        default_model: "glm-5.3",
    },
    Provider {
        id: "bigmodel-payg",
        base_url: "https://open.bigmodel.cn/api/paas/v4",
        key_env_vars: &["BIGMODEL_API_KEY"],
        default_model: "glm-5.3-flash",
    },
];

/// Returns all valid provider IDs (for CLI validation / error messages).
pub fn valid_provider_ids() -> Vec<&'static str> {
    PROVIDERS.iter().map(|p| p.id).collect()
}

/// Auto-select default provider based on available API keys.
/// sk-sp- key prefix → bailian-token, else bailian-payg.
fn auto_select_provider() -> &'static Provider {
    let key = std::env::var("BAILIAN_API_KEY")
        .or_else(|_| std::env::var("Qwen_Dec_2026"))
        .unwrap_or_default();
    if key.starts_with("sk-sp-") {
        &PROVIDERS[0] // bailian-token
    } else {
        &PROVIDERS[1] // bailian-payg
    }
}

fn find_provider(id: &str) -> Result<&'static Provider> {
    PROVIDERS.iter().find(|p| p.id == id).ok_or_else(|| {
        let valid: Vec<&str> = PROVIDERS.iter().map(|p| p.id).collect();
        anyhow::anyhow!(
            "unknown provider '{}'; valid ids: {}",
            id,
            valid.join(", ")
        )
    })
}

/// Call the LLM assist endpoint.
/// `provider_id`: if Some, use that provider; if None, auto-select (sk-sp- → bailian-token, else bailian-payg).
pub fn assist(provider_id: Option<&str>, task: &str, content: &str) -> Result<String> {
    let provider = match provider_id {
        Some(id) => find_provider(id)?,
        None => auto_select_provider(),
    };

    // Resolve API key: first env var found in the provider's list wins
    let key = provider
        .key_env_vars
        .iter()
        .find_map(|var| std::env::var(var).ok())
        .with_context(|| {
            format!(
                "LLM assist (provider '{}') requested but none of the expected env vars are set: {}",
                provider.id,
                provider.key_env_vars.join(", ")
            )
        })?;

    // Resolve base URL: generic LLM_BASE_URL > per-provider {ID}_BASE_URL > table default
    let id_upper = provider.id.replace('-', "_").to_uppercase();
    let base = std::env::var("LLM_BASE_URL")
        .or_else(|_| std::env::var(format!("{id_upper}_BASE_URL")))
        .unwrap_or_else(|_| provider.base_url.to_string());

    // Resolve model: generic LLM_MODEL > per-provider {ID}_MODEL > table default
    let model = std::env::var("LLM_MODEL")
        .or_else(|_| std::env::var(format!("{id_upper}_MODEL")))
        .unwrap_or_else(|_| provider.default_model.to_string());

    // Build request body
    let mut body = json!({
        "model": model,
        "messages": [
            {"role": "system", "content": "You normalize Chinese university timetable data. Answer with structured markdown only."},
            {"role": "user", "content": format!("{task}\n\n---\n{content}")}
        ],
        "temperature": 0.1,
    });

    // enable_thinking:false ONLY for qwen providers (bailian-*);
    // other providers reject unknown fields.
    if provider.id.starts_with("bailian-") {
        body["enable_thinking"] = json!(false);
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()?;
    let resp = client
        .post(format!("{base}/chat/completions"))
        .bearer_auth(&key)
        .json(&body)
        .send()
        .context("LLM request failed")?;
    let status = resp.status();
    let v: serde_json::Value = resp.json().context("LLM response not JSON")?;
    if !status.is_success() {
        bail!("LLM HTTP {status}: {v}");
    }
    Ok(v["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string())
}
