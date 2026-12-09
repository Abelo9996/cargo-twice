use std::{env, fs, process::ExitCode};

const USAGE: &str = "cargo twins BEFORE.json AFTER.json [--html REPORT.html] [--check]\ncargo twins --demo [--html REPORT.html] [--check]";
fn run() -> Result<u8, String> {
    let mut args: Vec<_> = env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("twins") {
        args.remove(0);
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return Ok(0);
    }
    let mut paths = Vec::new();
    let (mut demo, mut check, mut report) = (false, false, None);
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--demo" => demo = true,
            "--check" => check = true,
            "--html" => report = Some(iter.next().ok_or("--html needs an output path")?),
            flag if flag.starts_with('-') => return Err(format!("unknown option {flag}\n{USAGE}")),
            _ => paths.push(arg),
        }
    }
    let load = |p: &str| fs::read(p).map_err(|e| format!("{p}: {e}"));
    let (before, after) = match (demo, paths.as_slice()) {
        (true, []) => (
            include_bytes!("../examples/before.json").to_vec(),
            include_bytes!("../examples/after.json").to_vec(),
        ),
        (false, [a, b]) => (load(a)?, load(b)?),
        _ => return Err(USAGE.into()),
    };
    let changes = cargo_twins::compare(&before, &after)?;
    if let Some(file) = report {
        let destination = fs::canonicalize(&file).ok();
        if paths.iter().any(|p| destination.is_some() && fs::canonicalize(p).ok() == destination) {
            return Err("report path must differ from both input paths".into());
        }
        fs::write(&file, cargo_twins::html(&changes)).map_err(|e| format!("{file}: {e}"))?;
    }
    print!("{}", cargo_twins::text(&changes));
    Ok(u8::from(
        check && changes.iter().any(|c| c.status == "introduced"),
    ))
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
