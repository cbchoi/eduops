#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::Path;

fn verify_corpus(path: &str) -> Result<(), String> {
    let root = Path::new(path);
    let fixture = root.join("empty-course.json");
    let content = fs::read_to_string(&fixture).map_err(|err| {
        format!(
            "failed_to_read_fixture path={} error={err}",
            fixture.display()
        )
    })?;
    for required in [
        "FIXTURE-SLICE-A-EMPTY-COURSE",
        "live_external_action",
        "false",
    ] {
        if !content.contains(required) {
            return Err(format!("fixture_missing_required_marker marker={required}"));
        }
    }
    println!("fixture_corpus_status=ok path={}", root.display());
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let result = match args.as_slice() {
        [_, command, path] if command == "verify-corpus" => verify_corpus(path),
        _ => Err("usage: eduops_fixture verify-corpus <fixture-dir>".to_string()),
    };

    if let Err(message) = result {
        eprintln!("fixture_corpus_status=error {message}");
        std::process::exit(2);
    }
}
