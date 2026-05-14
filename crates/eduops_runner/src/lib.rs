#![forbid(unsafe_code)]

pub trait RunnerAdapter {
    fn adapter_id(&self) -> &'static str;
}
