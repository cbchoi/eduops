#![forbid(unsafe_code)]

pub trait CredentialAdapter {
    fn adapter_id(&self) -> &'static str;
}

pub struct NoCredentialLookupAdapter;

impl CredentialAdapter for NoCredentialLookupAdapter {
    fn adapter_id(&self) -> &'static str {
        "no-credential-lookup"
    }
}
