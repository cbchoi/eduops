#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivacyNamingScope {
    Repository,
    Branch,
    Team,
    Ref,
}

impl PrivacyNamingScope {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::Repository => "repository",
            Self::Branch => "branch",
            Self::Team => "team",
            Self::Ref => "ref",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyNamingRequest {
    pub candidate: String,
    pub denylist: Vec<String>,
    pub scope: PrivacyNamingScope,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrivacyNamingDecision {
    Accept {
        sanitized_name: String,
        audit_event_id: String,
    },
    Block {
        code: String,
        reason: String,
        audit_event_id: String,
    },
}

#[must_use]
pub fn evaluate_privacy_naming(request: &PrivacyNamingRequest) -> PrivacyNamingDecision {
    let scope_token = request.scope.token();
    let candidate = request.candidate.as_str();

    if candidate.trim().is_empty() {
        return block(
            scope_token,
            "candidate is empty; pseudonymous naming required",
        );
    }

    let lower = candidate.to_ascii_lowercase();

    if lower.starts_with("ghp_") || lower.starts_with("github_pat_") {
        return block(
            scope_token,
            "candidate matches a GitHub PAT-shaped pattern (redacted)",
        );
    }

    if is_email_like(&lower) {
        return block(scope_token, "candidate matches an email-like pattern");
    }

    if is_ssn_like(candidate) {
        return block(
            scope_token,
            "candidate matches an SSN-like xxx-xx-xxxx digit pattern",
        );
    }

    for raw in &request.denylist {
        if raw.is_empty() {
            continue;
        }
        if lower.contains(&raw.to_ascii_lowercase()) {
            return block(
                scope_token,
                "candidate matches a known raw-value denylist entry (redacted)",
            );
        }
    }

    if has_long_digit_run(candidate, 6) {
        return block(
            scope_token,
            "candidate contains a long consecutive digit run (potential institutional id)",
        );
    }

    let sanitized = sanitize(candidate);
    PrivacyNamingDecision::Accept {
        sanitized_name: sanitized,
        audit_event_id: format!(
            "audit_github_privacy_accept_{scope_token}_{}",
            checksum(candidate)
        ),
    }
}

fn block(scope_token: &str, reason: &str) -> PrivacyNamingDecision {
    PrivacyNamingDecision::Block {
        code: "GITHUB_PRIVACY_POLICY_VIOLATION".to_string(),
        reason: reason.to_string(),
        audit_event_id: format!("audit_github_privacy_block_{scope_token}"),
    }
}

fn is_email_like(lower: &str) -> bool {
    if let Some(at_idx) = lower.find('@') {
        let after = &lower[at_idx + 1..];
        return after.contains('.') && !after.starts_with('.');
    }
    false
}

fn is_ssn_like(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 11 {
        return false;
    }
    for window in bytes.windows(11) {
        if window[3] == b'-'
            && window[6] == b'-'
            && window[0..3].iter().all(|b| b.is_ascii_digit())
            && window[4..6].iter().all(|b| b.is_ascii_digit())
            && window[7..11].iter().all(|b| b.is_ascii_digit())
        {
            return true;
        }
    }
    false
}

fn has_long_digit_run(value: &str, min: usize) -> bool {
    let mut run = 0;
    for ch in value.chars() {
        if ch.is_ascii_digit() {
            run += 1;
            if run >= min {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

fn sanitize(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() || matches!(lower, '-' | '_' | '.') {
            out.push(lower);
        } else {
            out.push('-');
        }
    }
    out
}

fn checksum(value: &str) -> String {
    // Tiny FNV-1a 64 over bytes; lets the audit id encode a stable suffix without
    // leaking the raw candidate string.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in value.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    format!("{hash:016x}")
}
