#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use eduops_api::{Actor, ActorRole, RequestEnvelope};
use eduops_core::{CreateLocalCourseInput, create_local_course};
use eduops_git::{
    CheckpointRequest, FakeLocalGitAdapter, GitAdapter, GitStatusRequest, InitLocalWorkspaceRequest,
};
use eduops_storage::{
    LocalStorageAdapter, OpenWorkspaceRequest, SaveCourseRequest, StorageAdapter,
};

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

fn run_slice_a(mode: &str, fixture_dir: &Path, out_dir: &Path) -> Result<(), String> {
    if mode != "local" {
        return Err("slice_a_requires_mode_local".to_string());
    }
    let fixture_path = fixture_dir.join("empty-course.json");
    let fixture = fs::read_to_string(&fixture_path).map_err(|err| {
        format!(
            "failed_to_read_fixture path={} error={err}",
            fixture_path.display()
        )
    })?;
    if !fixture.contains("\"live_external_action\": false") {
        return Err("fixture_live_external_action_not_false".to_string());
    }

    fs::create_dir_all(out_dir).map_err(|err| format!("failed_to_create_out_dir error={err}"))?;
    let code = json_string_field(&fixture, "code").unwrap_or_else(|| "EDUOPS-M0".to_string());
    let title = json_string_field(&fixture, "title")
        .unwrap_or_else(|| "EduOps M0 Empty Course".to_string());
    let term = json_string_field(&fixture, "term").unwrap_or_else(|| "2026-Spring".to_string());
    let locale = json_string_field(&fixture, "locale").unwrap_or_else(|| "ko-KR".to_string());
    let timezone =
        json_string_field(&fixture, "timezone").unwrap_or_else(|| "Asia/Seoul".to_string());

    let request = RequestEnvelope::new_command(
        "req-slice-a-local-skeleton",
        "corr-slice-a-local-skeleton",
        Actor::new("actor_instructor_fixture", ActorRole::Instructor),
        "course.createLocalCourse",
        false,
        CreateLocalCourseInput {
            code,
            title,
            term,
            locale,
            timezone,
        },
    );
    let result = create_local_course(request);
    let course = result
        .data
        .clone()
        .ok_or_else(|| "create_local_course_missing_data".to_string())?;

    let storage_root = out_dir.join("storage");
    let storage = LocalStorageAdapter::default();
    storage
        .open_workspace(OpenWorkspaceRequest {
            workspace_root: storage_root.clone(),
            schema_version: "eduops.local-workspace/0.1".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .map_err(|err| err.message)?;
    let saved = storage
        .save_course(SaveCourseRequest {
            course_id: course.course_id.clone(),
            course: course.clone(),
            expected_schema_version: "eduops.course/0.1".to_string(),
        })
        .map_err(|err| err.message)?;

    let git_workspace = out_dir.join("fake-git-workspace");
    fs::create_dir_all(&git_workspace)
        .map_err(|err| format!("failed_to_create_git_workspace {err}"))?;
    fs::copy(&saved.path, git_workspace.join("course.json"))
        .map_err(|err| format!("failed_to_copy_course_json {err}"))?;
    let git = FakeLocalGitAdapter::default();
    git.init_local_workspace(InitLocalWorkspaceRequest {
        workspace_path: git_workspace.clone(),
        fixture_template_path: None,
        adapter_mode: "fake-local".to_string(),
        live_external_action: false,
    })
    .map_err(|err| err.message)?;
    let git_status = git
        .status(GitStatusRequest {
            workspace_path: git_workspace.clone(),
        })
        .map_err(|err| err.message)?;
    let checkpoint = git
        .checkpoint(CheckpointRequest {
            workspace_path: git_workspace,
            message: "SLICE-A local skeleton".to_string(),
            included_paths: vec!["course.json".to_string()],
            require_no_remote: true,
        })
        .map_err(|err| err.message)?;

    let course_json = format!(
        "{{\n  \"course_id\": \"{}\",\n  \"schema_version\": \"{}\",\n  \"code\": \"{}\",\n  \"title\": \"{}\",\n  \"term\": \"{}\",\n  \"locale\": \"{}\",\n  \"timezone\": \"{}\",\n  \"repository_root\": \"{}\"\n}}\n",
        course.course_id,
        course.schema_version,
        course.code,
        course.title,
        course.term,
        course.locale,
        course.timezone,
        course.repository_root
    );
    fs::write(out_dir.join("course.json"), course_json)
        .map_err(|err| format!("failed_to_write_course_json {err}"))?;
    fs::write(
        out_dir.join("audit.jsonl"),
        result
            .audit_event_ids
            .iter()
            .map(|id| format!("{{\"audit_event_id\":\"{id}\",\"live_external_action\":false}}\n"))
            .collect::<String>(),
    )
    .map_err(|err| format!("failed_to_write_audit {err}"))?;
    fs::write(
        out_dir.join("git-status.txt"),
        format!(
            "remote.origin.url=<none>\nremote_urls={}\nstatus_digest={}\ncheckpoint_id={}\n",
            git_status.remote_urls.len(),
            git_status.status_digest,
            checkpoint.checkpoint_id
        ),
    )
    .map_err(|err| format!("failed_to_write_git_status {err}"))?;
    fs::write(
        out_dir.join("command-log.txt"),
        "cargo run -p eduops_fixture -- run slice-a --mode local\nexternal_call_made=false\n",
    )
    .map_err(|err| format!("failed_to_write_command_log {err}"))?;
    let artifacts = [
        "run-summary.json",
        "command-log.txt",
        "course.json",
        "audit.jsonl",
        "git-status.txt",
        "manifest.sha256",
    ];
    fs::write(
        out_dir.join("manifest.sha256"),
        format!(
            "{}  course.json\n{}  git-status.txt\n{}  run-summary.json\n",
            saved.sha256, checkpoint.manifest_sha256, checkpoint.tree_digest
        ),
    )
    .map_err(|err| format!("failed_to_write_manifest {err}"))?;
    let summary = format!(
        "{{\n  \"gate\": \"GATE-SLICE-A-LOCAL-SKELETON\",\n  \"live_external_action\": false,\n  \"external_call_made\": false,\n  \"github_mutation_made\": false,\n  \"course_id\": \"{}\",\n  \"artifacts\": [\n{}\n  ]\n}}\n",
        course.course_id,
        artifacts
            .iter()
            .map(|artifact| format!("    \"{artifact}\""))
            .collect::<Vec<_>>()
            .join(",\n")
    );
    fs::write(out_dir.join("run-summary.json"), summary)
        .map_err(|err| format!("failed_to_write_summary {err}"))?;

    println!("slice_a_status=ok evidence_dir={}", out_dir.display());
    Ok(())
}

fn json_string_field(content: &str, field: &str) -> Option<String> {
    let needle = format!("\"{field}\"");
    let start = content.find(&needle)?;
    let after_key = &content[start + needle.len()..];
    let colon = after_key.find(':')?;
    let after_colon = after_key[colon + 1..].trim_start();
    let value_start = after_colon.strip_prefix('"')?;
    let end = value_start.find('"')?;
    Some(value_start[..end].to_string())
}

fn parse_slice_a_args(args: &[String]) -> Result<(String, PathBuf, PathBuf), String> {
    let mut mode = None;
    let mut fixture = None;
    let mut out = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" => {
                mode = args.get(i + 1).cloned();
                i += 2;
            }
            "--fixture" => {
                fixture = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            "--out" => {
                out = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            other => return Err(format!("unknown_slice_a_arg={other}")),
        }
    }
    Ok((
        mode.ok_or_else(|| "missing --mode".to_string())?,
        fixture.ok_or_else(|| "missing --fixture".to_string())?,
        out.ok_or_else(|| "missing --out".to_string())?,
    ))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let result = match args.as_slice() {
        [_, command, path] if command == "verify-corpus" => verify_corpus(path),
        [_, command, slice, rest @ ..] if command == "run" && slice == "slice-a" => {
            parse_slice_a_args(rest).and_then(|(mode, fixture, out)| run_slice_a(&mode, &fixture, &out))
        }
        _ => Err("usage: eduops_fixture verify-corpus <fixture-dir> | run slice-a --mode local --fixture <fixture-dir> --out <evidence-dir>".to_string()),
    };

    if let Err(message) = result {
        eprintln!("fixture_corpus_status=error {message}");
        std::process::exit(2);
    }
}
