#![forbid(unsafe_code)]

use std::collections::BTreeMap;

pub const CONFIG_SCHEMA_VERSION: &str = "eduops.config/0.1";

#[must_use]
pub fn config_schema_version() -> &'static str {
    CONFIG_SCHEMA_VERSION
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConfigScope {
    AppDefault,
    System,
    User,
    Course,
    Repository,
    RuntimeOverride,
}

impl ConfigScope {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AppDefault => "app_default",
            Self::System => "system",
            Self::User => "user",
            Self::Course => "course",
            Self::Repository => "repository",
            Self::RuntimeOverride => "runtime_override",
        }
    }

    #[must_use]
    pub fn precedence(self) -> u8 {
        match self {
            Self::AppDefault => 1,
            Self::System => 2,
            Self::User => 3,
            Self::Course => 4,
            Self::Repository => 5,
            Self::RuntimeOverride => 6,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigRecord {
    pub schema_version: String,
    pub scope: ConfigScope,
    pub key: String,
    pub value_json: String,
    pub source_ref: String,
    pub updated_by: String,
    pub created_at: String,
    pub updated_at: String,
}

impl ConfigRecord {
    #[must_use]
    pub fn new(
        scope: ConfigScope,
        key: impl Into<String>,
        value_json: impl Into<String>,
        source_ref: impl Into<String>,
        updated_by: impl Into<String>,
    ) -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION.to_string(),
            scope,
            key: key.into(),
            value_json: value_json.into(),
            source_ref: source_ref.into(),
            updated_by: updated_by.into(),
            created_at: "1970-01-01T00:00:00Z".to_string(),
            updated_at: "1970-01-01T00:00:00Z".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeTraceEntry {
    pub key: String,
    pub scope: ConfigScope,
    pub source_ref: String,
    pub overridden: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveConfig {
    pub schema_version: String,
    pub values: BTreeMap<String, String>,
    pub canonical_json: String,
    pub effective_hash_sha256: String,
    pub merge_trace: Vec<MergeTraceEntry>,
}

impl EffectiveConfig {
    #[must_use]
    pub fn value(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub code: String,
    pub message: String,
    pub safe_read_only_boot: bool,
    pub network_adapter_calls: u32,
}

impl ConfigError {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        let code = code.into();
        Self {
            message: code.clone(),
            code,
            safe_read_only_boot: false,
            network_adapter_calls: 0,
        }
    }

    #[must_use]
    pub fn safe_read_only(code: impl Into<String>) -> Self {
        let mut error = Self::new(code);
        error.safe_read_only_boot = true;
        error
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineFixtureRun {
    pub effective_config_hash: String,
    pub offline_mode: bool,
    pub network_adapter_calls: u32,
    pub github_adapter_calls: u32,
    pub live_external_action: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineFixtureEvidence {
    pub effective_config_hash: String,
    pub network_adapter_calls: u32,
    pub github_adapter_calls: u32,
    pub live_external_action: bool,
    pub audit_event_id: String,
}

pub fn validate_config_records(records: &[ConfigRecord]) -> Result<(), ConfigError> {
    for record in records {
        if record.schema_version != CONFIG_SCHEMA_VERSION {
            return Err(ConfigError::safe_read_only("EDUOPS_CONFIG_SCHEMA_VERSION"));
        }
        if !is_allowed_config_key(&record.key) {
            return Err(ConfigError::safe_read_only(
                "EDUOPS_CONFIG_UNKNOWN_PROTECTED_KEY",
            ));
        }
        if looks_like_raw_secret(&record.value_json) {
            return Err(ConfigError::safe_read_only(
                "EDUOPS_CONFIG_RAW_SECRET_VALUE",
            ));
        }
    }
    Ok(())
}

pub fn assert_offline_fixture_isolated(
    run: OfflineFixtureRun,
) -> Result<OfflineFixtureEvidence, ConfigError> {
    if !run.offline_mode || run.live_external_action {
        return Err(ConfigError::safe_read_only(
            "EDUOPS_CONFIG_OFFLINE_MODE_REQUIRED",
        ));
    }
    if run.network_adapter_calls != 0 || run.github_adapter_calls != 0 {
        let mut error = ConfigError::safe_read_only("EDUOPS_CONFIG_OFFLINE_EXTERNAL_CALL");
        error.network_adapter_calls = run.network_adapter_calls;
        return Err(error);
    }
    Ok(OfflineFixtureEvidence {
        effective_config_hash: run.effective_config_hash,
        network_adapter_calls: run.network_adapter_calls,
        github_adapter_calls: run.github_adapter_calls,
        live_external_action: run.live_external_action,
        audit_event_id: "audit_config_offline_fixture_zero_calls".to_string(),
    })
}

pub fn merge_effective_config(records: Vec<ConfigRecord>) -> Result<EffectiveConfig, ConfigError> {
    validate_config_records(&records)?;
    let mut ordered = records;
    ordered.sort_by(|left, right| {
        left.scope
            .precedence()
            .cmp(&right.scope.precedence())
            .then_with(|| left.key.cmp(&right.key))
            .then_with(|| left.source_ref.cmp(&right.source_ref))
    });

    let mut values = BTreeMap::new();
    let mut merge_trace = Vec::new();

    for record in ordered {
        if record.schema_version != CONFIG_SCHEMA_VERSION {
            return Err(ConfigError::new("EDUOPS_CONFIG_SCHEMA_VERSION"));
        }
        if looks_like_raw_secret(&record.value_json) {
            return Err(ConfigError::new("EDUOPS_CONFIG_RAW_SECRET_VALUE"));
        }
        let overridden = values.contains_key(&record.key);
        values.insert(record.key.clone(), record.value_json.clone());
        merge_trace.push(MergeTraceEntry {
            key: record.key,
            scope: record.scope,
            source_ref: record.source_ref,
            overridden,
        });
    }

    let canonical_json = canonical_effective_json(&values);
    let effective_hash_sha256 = sha256_hex(canonical_json.as_bytes());

    Ok(EffectiveConfig {
        schema_version: CONFIG_SCHEMA_VERSION.to_string(),
        values,
        canonical_json,
        effective_hash_sha256,
        merge_trace,
    })
}

fn canonical_effective_json(values: &BTreeMap<String, String>) -> String {
    let effective = values
        .iter()
        .map(|(key, value)| format!("\"{}\":{}", escape_json_string(key), value))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"effective\":{{{effective}}},\"schema_version\":\"{}\"}}",
        CONFIG_SCHEMA_VERSION
    )
}

fn is_allowed_config_key(key: &str) -> bool {
    matches!(
        key,
        "ui.locale"
            | "repository.evidence_mode"
            | "course.policy.allow_late_submission"
            | "diagnostics.fixture_mode"
            | "offline.enabled"
            | "workspace.root"
            | "evaluation.profile"
            | "export.profile"
            | "rendering.profile"
            | "diagnostics.log_level"
            | "update.channel"
    ) || key.starts_with("x_")
}

fn looks_like_raw_secret(value_json: &str) -> bool {
    let lower = value_json.to_ascii_lowercase();
    lower.contains("ghp_")
        || lower.contains("github_pat_")
        || lower.contains("raw_token")
        || lower.contains("secret_token")
}

fn escape_json_string(value: &str) -> String {
    let mut escaped = String::new();
    for ch in value.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            c => escaped.push(c),
        }
    }
    escaped
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = sha256(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    const H0: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut message = bytes.to_vec();
    let bit_len = (message.len() as u64) * 8;
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());

    let mut h = H0;
    for chunk in message.chunks(64) {
        let mut w = [0_u32; 64];
        for (idx, word) in chunk.chunks(4).take(16).enumerate() {
            w[idx] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for idx in 16..64 {
            let s0 =
                w[idx - 15].rotate_right(7) ^ w[idx - 15].rotate_right(18) ^ (w[idx - 15] >> 3);
            let s1 = w[idx - 2].rotate_right(17) ^ w[idx - 2].rotate_right(19) ^ (w[idx - 2] >> 10);
            w[idx] = w[idx - 16]
                .wrapping_add(s0)
                .wrapping_add(w[idx - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];

        for idx in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[idx])
                .wrapping_add(w[idx]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0_u8; 32];
    for (idx, value) in h.iter().enumerate() {
        out[idx * 4..idx * 4 + 4].copy_from_slice(&value.to_be_bytes());
    }
    out
}
