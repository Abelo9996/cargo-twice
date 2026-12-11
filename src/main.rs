use std::{
    env, fs,
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
};

const USAGE: &str = "cargo twice BEFORE.json AFTER.json [--html REPORT.html] [--check] [--check-growth]\ncargo twice --demo | --ripgrep [--html REPORT.html] [--check] [--check-growth]\n--check exits 1 for newly duplicated crates.\n--check-growth exits 1 when an already duplicated crate gains versions.\nPass both flags to check both cases. Replacing a version at the same count passes both.\nUse - for either snapshot to read cargo metadata from standard input. Use -- before paths starting with a dash.";
// Replace the directory entry so writing a report cannot truncate a hard-linked input.
fn write_report(path: &Path, html: &str) -> std::io::Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    for sequence in 0..128 {
        let temporary = parent.join(format!(
            ".cargo-twice-{}-{sequence}.tmp",
            std::process::id()
        ));
        let mut output = match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(output) => output,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        let written = output.write_all(html.as_bytes());
        drop(output);
        let result = written.and_then(|_| fs::rename(&temporary, path));
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        return result;
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "unable to create a temporary report",
    ))
}

fn load_snapshot(path: &str) -> Result<Vec<u8>, String> {
    let (source, bytes) = if path == "-" {
        let mut bytes = Vec::new();
        io::stdin()
            .lock()
            .read_to_end(&mut bytes)
            .map_err(|e| format!("standard input: {e}"))?;
        ("standard input", bytes)
    } else {
        (path, fs::read(path).map_err(|e| format!("{path}: {e}"))?)
    };
    if bytes.iter().all(u8::is_ascii_whitespace) {
        let action = if path == "-" { "Pipe" } else { "Capture" };
        return Err(format!(
            "{source} contained no snapshot. {action} cargo metadata --format-version 1 without --no-deps."
        ));
    }
    Ok(bytes)
}

fn run() -> Result<u8, String> {
    let mut args: Vec<_> = env::args().skip(1).collect();
    if matches!(args.first().map(String::as_str), Some("twice" | "twins")) {
        args.remove(0);
    }
    if args
        .iter()
        .take_while(|arg| arg.as_str() != "--")
        .any(|arg| arg == "--help" || arg == "-h")
    {
        println!("{USAGE}");
        return Ok(0);
    }
    let mut paths = Vec::new();
    let (mut example, mut check, mut report) = (None, false, None);
    let mut check_growth = false;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--demo" | "--ripgrep" => {
                if example.replace(arg).is_some() {
                    return Err("choose one example".into());
                }
            }
            "--check" => check = true,
            "--check-growth" => check_growth = true,
            "--html" => {
                if report.is_some() {
                    return Err("pass --html once with a single report path".into());
                }
                report = Some(
                    iter.next()
                        .filter(|path| !path.starts_with('-'))
                        .ok_or("--html needs an output path")?,
                );
            }
            "--" => {
                paths.extend(iter);
                break;
            }
            flag if flag != "-" && flag.starts_with('-') => {
                return Err(format!("unknown option {flag}\n{USAGE}"))
            }
            _ => paths.push(arg),
        }
    }
    let (before, after) = match (example.as_deref(), paths.as_slice()) {
        (Some("--demo"), []) => (
            include_bytes!("../examples/before.json").to_vec(),
            include_bytes!("../examples/after.json").to_vec(),
        ),
        (Some("--ripgrep"), []) => (
            include_bytes!("../examples/ripgrep/before.json").to_vec(),
            include_bytes!("../examples/ripgrep/after.json").to_vec(),
        ),
        (None, [a, b]) if a == "-" && b == "-" => {
            return Err("only one snapshot can come from standard input".into());
        }
        (None, [a, b]) => (load_snapshot(a)?, load_snapshot(b)?),
        _ => return Err(USAGE.into()),
    };
    let changes = cargo_twice::compare(&before, &after)?;
    if let Some(file) = report {
        let destination = fs::canonicalize(&file).ok();
        if paths
            .iter()
            .filter(|p| p.as_str() != "-")
            .any(|p| destination.is_some() && fs::canonicalize(p).ok() == destination)
        {
            return Err("report path must differ from both input paths".into());
        }
        write_report(Path::new(&file), &cargo_twice::html(&changes))
            .map_err(|e| format!("{file}: {e}"))?;
    }
    print!("{}", cargo_twice::text(&changes));
    let introduced = check && changes.iter().any(|c| c.status == "introduced");
    let grew = check_growth
        && changes
            .iter()
            .any(|c| c.before.len() >= 2 && c.after.len() > c.before.len());
    if grew {
        eprintln!("An already duplicated crate gained versions. Use the reported parent paths to review dependency requirements, then rerun --check-growth.");
    }
    Ok(u8::from(introduced || grew))
}
fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::from(2)
        }
    }
}
