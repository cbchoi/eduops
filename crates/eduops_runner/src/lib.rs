#![forbid(unsafe_code)]

pub const RUNNER_INPUT_SCHEMA_VERSION: &str = "eduops.runner.input/0.1";

pub trait RunnerAdapter {
    fn adapter_id(&self) -> &'static str;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerError {
    pub code: String,
    pub message: String,
}

impl RunnerError {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunnerLanguage {
    C11,
    C17,
    Cpp17,
    Cpp20,
}

impl RunnerLanguage {
    pub fn token(self) -> &'static str {
        match self {
            Self::C11 => "c11",
            Self::C17 => "c17",
            Self::Cpp17 => "cpp17",
            Self::Cpp20 => "cpp20",
        }
    }

    fn parse(value: &str) -> Result<Self, RunnerError> {
        match value {
            "c11" => Ok(Self::C11),
            "c17" => Ok(Self::C17),
            "cpp17" => Ok(Self::Cpp17),
            "cpp20" => Ok(Self::Cpp20),
            other => Err(RunnerError::new(
                "EDUOPS_RUNNER_LANGUAGE_UNSUPPORTED",
                format!("language `{other}` is not an accepted C/C++ profile"),
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerSourceFile {
    pub path: String,
    pub sha256: String,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerStdinFixture {
    pub path: String,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerExpectedOutput {
    pub path: String,
    pub sha256: String,
    pub comparison: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerInputPackageDraft {
    pub request_id: String,
    pub course_id: String,
    pub assignment_id: String,
    pub assignment_version: String,
    pub submission_id: String,
    pub submission_snapshot_sha: Option<String>,
    pub language: String,
    pub toolchain_profile_id: String,
    pub source_files: Vec<RunnerSourceFile>,
    pub stdin_fixture: Option<RunnerStdinFixture>,
    pub expected_outputs: Vec<RunnerExpectedOutput>,
    pub resource_limits_profile: String,
    pub sandbox_profile: String,
    pub evidence_profile: String,
    pub audit_event_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerInputPackage {
    pub schema_version: String,
    pub request_id: String,
    pub course_id: String,
    pub assignment_id: String,
    pub assignment_version: String,
    pub submission_id: String,
    pub submission_snapshot_sha: Option<String>,
    pub language: RunnerLanguage,
    pub toolchain_profile_id: String,
    pub source_files: Vec<RunnerSourceFile>,
    pub stdin_fixture: Option<RunnerStdinFixture>,
    pub expected_outputs: Vec<RunnerExpectedOutput>,
    pub resource_limits_profile: String,
    pub sandbox_profile: String,
    pub evidence_profile: String,
    pub audit_event_id: String,
    pub canonical_json: String,
    pub canonical_json_sha256: String,
}

impl RunnerInputPackage {
    pub fn from_draft(draft: RunnerInputPackageDraft) -> Result<Self, RunnerError> {
        require_field("request_id", &draft.request_id)?;
        require_field("course_id", &draft.course_id)?;
        require_field("assignment_id", &draft.assignment_id)?;
        require_field("assignment_version", &draft.assignment_version)?;
        require_field("submission_id", &draft.submission_id)?;
        require_field("language", &draft.language)?;
        require_field("toolchain_profile_id", &draft.toolchain_profile_id)?;
        require_field("resource_limits_profile", &draft.resource_limits_profile)?;
        require_field("sandbox_profile", &draft.sandbox_profile)?;
        require_field("evidence_profile", &draft.evidence_profile)?;
        require_field("audit_event_id", &draft.audit_event_id)?;

        let language = RunnerLanguage::parse(&draft.language)?;

        if draft.source_files.is_empty() {
            return Err(RunnerError::new(
                "EDUOPS_RUNNER_INPUT_SOURCE_FILES_EMPTY",
                "source_files must contain at least one entry",
            ));
        }
        for src in &draft.source_files {
            require_field("source_files[].path", &src.path)?;
            require_field("source_files[].sha256", &src.sha256)?;
            require_field("source_files[].role", &src.role)?;
            require_relative_path(&src.path)?;
        }
        if let Some(stdin) = &draft.stdin_fixture {
            require_field("stdin_fixture.path", &stdin.path)?;
            require_field("stdin_fixture.sha256", &stdin.sha256)?;
            require_relative_path(&stdin.path)?;
        }
        for out in &draft.expected_outputs {
            require_field("expected_outputs[].path", &out.path)?;
            require_field("expected_outputs[].sha256", &out.sha256)?;
            require_field("expected_outputs[].comparison", &out.comparison)?;
            require_relative_path(&out.path)?;
        }

        let canonical_json = canonical_input_package_json(&draft, language);
        let canonical_json_sha256 = sha256_hex(canonical_json.as_bytes());

        Ok(Self {
            schema_version: RUNNER_INPUT_SCHEMA_VERSION.to_string(),
            request_id: draft.request_id,
            course_id: draft.course_id,
            assignment_id: draft.assignment_id,
            assignment_version: draft.assignment_version,
            submission_id: draft.submission_id,
            submission_snapshot_sha: draft.submission_snapshot_sha,
            language,
            toolchain_profile_id: draft.toolchain_profile_id,
            source_files: draft.source_files,
            stdin_fixture: draft.stdin_fixture,
            expected_outputs: draft.expected_outputs,
            resource_limits_profile: draft.resource_limits_profile,
            sandbox_profile: draft.sandbox_profile,
            evidence_profile: draft.evidence_profile,
            audit_event_id: draft.audit_event_id,
            canonical_json,
            canonical_json_sha256,
        })
    }

    pub fn language_token(&self) -> &'static str {
        self.language.token()
    }
}

fn require_field(name: &str, value: &str) -> Result<(), RunnerError> {
    if value.trim().is_empty() {
        return Err(RunnerError::new(
            "EDUOPS_RUNNER_INPUT_REQUIRED_FIELD_MISSING",
            format!("required field `{name}` is empty"),
        ));
    }
    Ok(())
}

fn require_relative_path(path: &str) -> Result<(), RunnerError> {
    if path.is_empty()
        || path.starts_with('/')
        || path.starts_with('~')
        || path.contains('\\')
        || path.contains(":")
    {
        return Err(RunnerError::new(
            "EDUOPS_RUNNER_INPUT_PATH_ESCAPE",
            format!("path `{path}` is not a permitted relative fixture path"),
        ));
    }
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(RunnerError::new(
                "EDUOPS_RUNNER_INPUT_PATH_ESCAPE",
                format!("path `{path}` contains a forbidden segment"),
            ));
        }
    }
    Ok(())
}

fn canonical_input_package_json(
    draft: &RunnerInputPackageDraft,
    language: RunnerLanguage,
) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"assignment_id\":");
    out.push_str(&quote(&draft.assignment_id));
    out.push_str(",\"assignment_version\":");
    out.push_str(&quote(&draft.assignment_version));
    out.push_str(",\"audit_event_id\":");
    out.push_str(&quote(&draft.audit_event_id));
    out.push_str(",\"course_id\":");
    out.push_str(&quote(&draft.course_id));
    out.push_str(",\"evidence_profile\":");
    out.push_str(&quote(&draft.evidence_profile));
    out.push_str(",\"expected_outputs\":");
    out.push_str(&canonical_expected_outputs(&draft.expected_outputs));
    out.push_str(",\"language\":");
    out.push_str(&quote(language.token()));
    out.push_str(",\"request_id\":");
    out.push_str(&quote(&draft.request_id));
    out.push_str(",\"resource_limits_profile\":");
    out.push_str(&quote(&draft.resource_limits_profile));
    out.push_str(",\"sandbox_profile\":");
    out.push_str(&quote(&draft.sandbox_profile));
    out.push_str(",\"schema_version\":");
    out.push_str(&quote(RUNNER_INPUT_SCHEMA_VERSION));
    out.push_str(",\"source_files\":");
    out.push_str(&canonical_source_files(&draft.source_files));
    out.push_str(",\"stdin_fixture\":");
    out.push_str(&canonical_stdin_fixture(draft.stdin_fixture.as_ref()));
    out.push_str(",\"submission_id\":");
    out.push_str(&quote(&draft.submission_id));
    out.push_str(",\"submission_snapshot_sha\":");
    out.push_str(&canonical_optional_string(
        draft.submission_snapshot_sha.as_deref(),
    ));
    out.push_str(",\"toolchain_profile_id\":");
    out.push_str(&quote(&draft.toolchain_profile_id));
    out.push('}');
    out
}

fn canonical_source_files(items: &[RunnerSourceFile]) -> String {
    let mut out = String::new();
    out.push('[');
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        out.push_str("\"path\":");
        out.push_str(&quote(&item.path));
        out.push_str(",\"role\":");
        out.push_str(&quote(&item.role));
        out.push_str(",\"sha256\":");
        out.push_str(&quote(&item.sha256));
        out.push('}');
    }
    out.push(']');
    out
}

fn canonical_expected_outputs(items: &[RunnerExpectedOutput]) -> String {
    let mut out = String::new();
    out.push('[');
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        out.push_str("\"comparison\":");
        out.push_str(&quote(&item.comparison));
        out.push_str(",\"path\":");
        out.push_str(&quote(&item.path));
        out.push_str(",\"sha256\":");
        out.push_str(&quote(&item.sha256));
        out.push('}');
    }
    out.push(']');
    out
}

fn canonical_stdin_fixture(value: Option<&RunnerStdinFixture>) -> String {
    match value {
        None => "null".to_string(),
        Some(stdin) => {
            let mut out = String::new();
            out.push('{');
            out.push_str("\"path\":");
            out.push_str(&quote(&stdin.path));
            out.push_str(",\"sha256\":");
            out.push_str(&quote(&stdin.sha256));
            out.push('}');
            out
        }
    }
}

fn canonical_optional_string(value: Option<&str>) -> String {
    match value {
        None => "null".to_string(),
        Some(v) => quote(v),
    }
}

fn quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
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
