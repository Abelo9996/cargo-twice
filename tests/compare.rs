use cargo_twice::{compare, html, text};
use serde_json::{json, Value};

const BEFORE: &[u8] = include_bytes!("../examples/before.json");
const AFTER: &[u8] = include_bytes!("../examples/after.json");

#[test]
fn introduced_and_resolved() {
    let changes = compare(BEFORE, AFTER).unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].status, "introduced");
    assert_eq!(
        changes[0].after["0.4.8"],
        ["receipt 0.1.0", "serde_json 1.0.64", "itoa 0.4.8"]
    );
    assert_eq!(compare(AFTER, BEFORE).unwrap()[0].status, "resolved");
    assert!(compare(AFTER, AFTER).unwrap().is_empty());
}
#[test]
fn inputs_must_include_the_resolved_graph() {
    let mut data: Value = serde_json::from_slice(BEFORE).unwrap();
    data["resolve"] = Value::Null;
    assert!(compare(BEFORE, data.to_string().as_bytes())
        .unwrap_err()
        .contains("--no-deps"));
}
#[test]
fn cycles_shared_edges_and_unreachable_packages() {
    let data = json!({"packages":[{"name":"app","version":"1","id":"a"},{"name":"app","version":"2","id":"b"},{"name":"app","version":"3","id":"c"}],
      "workspace_members":["a"],"resolve":{"nodes":[{"id":"a","dependencies":["b","b"]},{"id":"b","dependencies":["a"]},{"id":"c","dependencies":[]}]}});
    let values = compare(BEFORE, data.to_string().as_bytes()).unwrap();
    assert_eq!(values[0].after.len(), 2);
    assert_eq!(values[0].after["2"], ["app 1", "app 2"]);
    assert!(!text(&values).contains("app 3"));
}
#[test]
fn html_treats_names_as_text() {
    let renamed = String::from_utf8(AFTER.to_owned())
        .unwrap()
        .replace("itoa", "<widget>");
    let output = html(&compare(BEFORE, renamed.as_bytes()).unwrap());
    assert!(output.contains("&lt;widget&gt;"));
    assert!(!output.contains("<widget>"));
}

#[test]
fn stdin_works_on_either_side_and_preserves_gate_status() {
    use std::io::Write;
    use std::path::Path;
    use std::process::{Command, Stdio};

    let binary = env!("CARGO_BIN_EXE_cargo-twice");
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/before.json");
    for stream_before in [false, true] {
        let mut cmd = Command::new(binary);
        if stream_before {
            cmd.arg("-").arg(&base);
        } else {
            cmd.arg(&base).arg("-");
        }
        let mut child = cmd
            .arg("--check")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(AFTER).unwrap();
        let result = child.wait_with_output().unwrap();
        let (status, expected) = if stream_before {
            (0, compare(AFTER, BEFORE).unwrap())
        } else {
            (1, compare(BEFORE, AFTER).unwrap())
        };
        assert_eq!(result.status.code(), Some(status));
        assert_eq!(result.stdout, text(&expected).as_bytes());
    }

    let empty = Command::new(binary)
        .arg(&base)
        .arg("-")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(empty.status.code(), Some(2));
    assert!(String::from_utf8(empty.stderr)
        .unwrap()
        .contains("Pipe cargo metadata --format-version 1"));

    let result = Command::new(binary).args(["-", "-"]).output().unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8(result.stderr)
        .unwrap()
        .contains("only one"));
}

#[test]
fn growth_gate_checks_only_crates_that_were_already_duplicated() {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let root = std::env::temp_dir().join(format!("cargo-twice-growth-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("baseline.json");
    let mut grown: Value = serde_json::from_slice(AFTER).unwrap();
    let nodes = grown["resolve"]["nodes"].as_array_mut().unwrap();
    nodes
        .iter_mut()
        .find(|node| node["id"] == "receipt@0.1.0")
        .unwrap()["dependencies"]
        .as_array_mut()
        .unwrap()
        .push(json!("another-itoa"));
    nodes.push(json!({"id": "another-itoa", "dependencies": []}));
    grown["packages"].as_array_mut().unwrap().push(json!({
        "id": "another-itoa", "name": "itoa", "version": "0.3.4"
    }));
    let mut replacement: Value = serde_json::from_slice(AFTER).unwrap();
    replacement["packages"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|package| package["id"] == "itoa@1.0.15")
        .unwrap()["version"] = json!("1.0.16");
    let replacement = replacement.to_string();
    let grown = grown.to_string();
    for (baseline, candidate, old_status, growth_status) in [
        (BEFORE, AFTER, 1, 0),
        (AFTER, grown.as_bytes(), 0, 1),
        (grown.as_bytes(), AFTER, 0, 0),
        (AFTER, replacement.as_bytes(), 0, 0),
    ] {
        std::fs::write(&path, baseline).unwrap();
        for (flags, expected) in [
            (&["--check"][..], old_status),
            (&["--check-growth"][..], growth_status),
            (
                &["--check", "--check-growth"][..],
                old_status.max(growth_status),
            ),
        ] {
            let mut child = Command::new(env!("CARGO_BIN_EXE_cargo-twice"))
                .arg(&path)
                .arg("-")
                .args(flags)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            child.stdin.take().unwrap().write_all(candidate).unwrap();
            let output = child.wait_with_output().unwrap();
            assert_eq!(output.status.code(), Some(expected));
            if candidate == replacement.as_bytes() {
                let text = String::from_utf8(output.stdout).unwrap();
                assert!(text.contains("removed version 1.0.15"));
                assert!(text.contains("added version 1.0.16"));
            }
        }
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn html_report_explains_how_to_review_a_new_duplicate() {
    let introduced = cargo_twice::compare(BEFORE, AFTER).unwrap();
    let resolved = cargo_twice::compare(AFTER, BEFORE).unwrap();
    let next_step = "update compatible dependency requirements, and rerun --check";
    assert!(cargo_twice::html(&introduced).contains(next_step));
    assert!(!cargo_twice::html(&resolved).contains(next_step));
}

#[test]
fn an_empty_snapshot_file_names_the_path_and_capture_command() {
    use std::process::Command;

    let empty = std::env::temp_dir().join(format!(
        "cargo-twice-{}-empty snapshot.json",
        std::process::id()
    ));
    std::fs::write(&empty, b" \n").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_cargo-twice"))
        .args([&empty, &empty])
        .output()
        .unwrap();
    std::fs::remove_file(&empty).unwrap();
    assert_eq!(result.status.code(), Some(2));
    let message = String::from_utf8(result.stderr).unwrap();
    assert!(message.contains("empty snapshot.json contained no snapshot"));
    assert!(message.contains("cargo metadata --format-version 1"));
}

#[test]
fn rejects_ambiguous_report_destinations() {
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_cargo-twice"))
        .args(["--ripgrep", "--html", "first.html", "--html", "second.html"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("pass --html once"));
}

#[test]
fn option_terminator_preserves_snapshot_filenames() {
    use std::fs;
    use std::process::Command;

    let directory = std::env::temp_dir().join(format!("cargo-twice-dash-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("--help"), BEFORE).unwrap();
    fs::write(directory.join("-after.json"), AFTER).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cargo-twice"))
        .current_dir(&directory)
        .args(["--check", "--", "--help", "-after.json"])
        .output()
        .unwrap();
    fs::remove_dir_all(directory).unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("introduced"));
}
