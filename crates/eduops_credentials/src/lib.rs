#![forbid(unsafe_code)]

use std::collections::BTreeMap;

pub trait CredentialAdapter {
    fn adapter_id(&self) -> &'static str;
}

pub struct NoCredentialLookupAdapter;

impl CredentialAdapter for NoCredentialLookupAdapter {
    fn adapter_id(&self) -> &'static str {
        "no-credential-lookup"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialProvider {
    GitHub,
    SelfHostedGit,
    ExportConverter,
    UpdateSigning,
}

impl CredentialProvider {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::GitHub => "github",
            Self::SelfHostedGit => "self_hosted_git",
            Self::ExportConverter => "export_converter",
            Self::UpdateSigning => "update_signing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialStatus {
    Active,
    Expired,
    Revoked,
    RotationRequired,
    Quarantined,
}

impl CredentialStatus {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
            Self::RotationRequired => "rotation_required",
            Self::Quarantined => "quarantined",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterCredentialReferenceRequest {
    pub provider: CredentialProvider,
    pub proof: String,
    pub allowed_scopes: Vec<String>,
    pub dry_run: bool,
    pub created_by: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RotateCredentialReferenceRequest {
    pub credential_ref_id: String,
    pub proof: String,
    pub reason: String,
    pub rotated_by: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialReference {
    pub credential_ref_id: String,
    pub provider: CredentialProvider,
    pub secret_locator: String,
    pub fingerprint_sha256: String,
    pub created_by: String,
    pub created_at: String,
    pub rotated_at: Option<String>,
    pub expires_at: Option<String>,
    pub status: CredentialStatus,
    pub allowed_scopes: Vec<String>,
    pub audit_event: String,
}

impl CredentialReference {
    #[must_use]
    pub fn redacted_record(&self) -> String {
        format!(
            "{{\"allowed_scopes\":[{}],\"credential_ref_id\":\"{}\",\"fingerprint_sha256\":\"{}\",\"provider\":\"{}\",\"secret_locator\":\"<redacted>\",\"status\":\"{}\"}}",
            self.allowed_scopes
                .iter()
                .map(|scope| format!("\"{}\"", escape_json_string(scope)))
                .collect::<Vec<_>>()
                .join(","),
            escape_json_string(&self.credential_ref_id),
            self.fingerprint_sha256,
            self.provider.as_str(),
            self.status.as_str()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialRotationEvidence {
    pub old_ref: CredentialReference,
    pub new_ref: CredentialReference,
    pub audit_event: String,
}

impl CredentialRotationEvidence {
    #[must_use]
    pub fn redacted_record(&self) -> String {
        format!(
            "{{\"audit_event\":\"{}\",\"new_ref\":{},\"old_ref\":{}}}",
            escape_json_string(&self.audit_event),
            self.new_ref.redacted_record(),
            self.old_ref.redacted_record()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialError {
    pub code: String,
    pub message: String,
}

impl CredentialError {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        let code = code.into();
        Self {
            message: code.clone(),
            code,
        }
    }
}

#[derive(Debug, Default)]
pub struct CredentialReferenceStore {
    records: BTreeMap<String, CredentialReference>,
    sequence: u64,
}

impl CredentialReferenceStore {
    pub fn register_reference(
        &mut self,
        request: RegisterCredentialReferenceRequest,
    ) -> Result<CredentialReference, CredentialError> {
        if !request.dry_run {
            return Err(CredentialError::new("EDUOPS_CREDENTIAL_DRY_RUN_REQUIRED"));
        }
        if request.proof.trim().is_empty() {
            return Err(CredentialError::new("EDUOPS_CREDENTIAL_EMPTY_PROOF"));
        }
        self.sequence += 1;
        let fingerprint_sha256 = sha256_hex(request.proof.as_bytes());
        let credential_ref_id = format!(
            "cred_{}_{}_{:04}",
            request.provider.as_str(),
            &fingerprint_sha256[..12],
            self.sequence
        );
        let reference = CredentialReference {
            credential_ref_id: credential_ref_id.clone(),
            provider: request.provider,
            secret_locator: format!("fixture://credential-store/{credential_ref_id}"),
            fingerprint_sha256,
            created_by: request.created_by,
            created_at: "1970-01-01T00:00:00Z".to_string(),
            rotated_at: None,
            expires_at: None,
            status: CredentialStatus::Active,
            allowed_scopes: request.allowed_scopes,
            audit_event: format!("audit_credential_register_{credential_ref_id}"),
        };
        self.records
            .insert(credential_ref_id.clone(), reference.clone());
        Ok(reference)
    }

    pub fn get_status(
        &self,
        credential_ref_id: &str,
    ) -> Result<CredentialReference, CredentialError> {
        self.records
            .get(credential_ref_id)
            .cloned()
            .ok_or_else(|| CredentialError::new("EDUOPS_CREDENTIAL_REF_NOT_FOUND"))
    }

    pub fn rotate_reference(
        &mut self,
        request: RotateCredentialReferenceRequest,
    ) -> Result<CredentialRotationEvidence, CredentialError> {
        let mut old_ref = self.get_status(&request.credential_ref_id)?;
        if old_ref.status == CredentialStatus::Revoked {
            return Err(CredentialError::new("EDUOPS_CREDENTIAL_REF_REVOKED"));
        }
        old_ref.status = CredentialStatus::Revoked;
        old_ref.rotated_at = Some("1970-01-01T00:00:00Z".to_string());
        old_ref.audit_event = format!("audit_credential_rotate_old_{}", old_ref.credential_ref_id);
        self.records
            .insert(old_ref.credential_ref_id.clone(), old_ref.clone());

        let new_ref = self.register_reference(RegisterCredentialReferenceRequest {
            provider: old_ref.provider,
            proof: request.proof,
            allowed_scopes: old_ref.allowed_scopes.clone(),
            dry_run: true,
            created_by: request.rotated_by,
        })?;

        Ok(CredentialRotationEvidence {
            old_ref,
            new_ref,
            audit_event: format!(
                "audit_credential_rotate_reason_{}",
                sanitize_audit_fragment(&request.reason)
            ),
        })
    }

    pub fn revoke_reference(
        &mut self,
        credential_ref_id: &str,
        reason: &str,
    ) -> Result<CredentialReference, CredentialError> {
        let mut reference = self.get_status(credential_ref_id)?;
        reference.status = CredentialStatus::Revoked;
        reference.audit_event = format!(
            "audit_credential_revoke_{}_{}",
            credential_ref_id,
            sanitize_audit_fragment(reason)
        );
        self.records
            .insert(reference.credential_ref_id.clone(), reference.clone());
        Ok(reference)
    }
}

fn sanitize_audit_fragment(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect()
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
