#![forbid(unsafe_code)]

pub trait ExportAdapter {
    fn adapter_id(&self) -> &'static str;
}
