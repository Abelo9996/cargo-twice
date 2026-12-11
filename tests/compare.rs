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

    let result = Command::new(binary).args(["-", "-"]).output().unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8(result.stderr)
        .unwrap()
        .contains("only one"));
}
