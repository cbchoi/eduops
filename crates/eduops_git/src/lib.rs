#![forbid(unsafe_code)]

pub mod github;

pub trait GitAdapter {
    fn adapter_id(&self) -> &'static str;
    fn external_call_made(&self) -> bool {
        false
    }
}

pub struct FakeLocalGitAdapter;

impl GitAdapter for FakeLocalGitAdapter {
    fn adapter_id(&self) -> &'static str {
        "fake-local-git"
    }
}
