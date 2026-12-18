//! Command-line entry point of the template plugin.
//!
//! ```text
//! main --healthcheck
//! main --input <payload.yaml> --output <result.yaml>
//! ```

use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use serde_json::Value;
use template_plugin::{analyze, execution_id, failure, healthcheck_info};

const USAGE: &str =
    "Usage:\n  main --healthcheck\n  main --input <payload.yaml> --output <result.yaml>";

/// The value after `flag` in the argument list.
fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|arg| arg == flag)
        .and_then(|index| args.get(index + 1))
        .map(String::as_str)
}

/// One progress line on stdout; the app shows it in the task panel.
fn progress(job_id: &str, percent: u8, stage: &str) {
    println!(r#"PROGRESS: {{"job_id":"{job_id}","percent":{percent},"stage":"{stage}"}}"#);
}

fn read_payload(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("could not read payload: {error}"))?;
    serde_yaml::from_str(&text).map_err(|error| format!("could not parse payload YAML: {error}"))
}

fn write_result(path: &Path, result: &Value) -> Result<(), String> {
    let yaml = serde_yaml::to_string(result).map_err(|error| error.to_string())?;
    std::fs::write(path, yaml).map_err(|error| format!("could not write result: {error}"))
}

fn run(input: &Path, output: &Path) -> ExitCode {
    let started = Instant::now();
    let elapsed = || started.elapsed().as_millis() as u64;
    let result = match read_payload(input) {
        Ok(payload) => {
            let id = execution_id(&payload).to_owned();
            progress(&id, 10, "reading_image");
            let result = analyze(&payload, elapsed);
            progress(&id, 100, "done");
            result
        }
        Err(error) => failure("exec_unknown", elapsed(), &error),
    };
    if let Err(error) = write_result(output, &result) {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    if result["status"] == "success" {
        ExitCode::SUCCESS
    } else {
        eprintln!("{}", result["error"].as_str().unwrap_or("analysis failed"));
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--healthcheck") {
        println!("{}", healthcheck_info());
        return ExitCode::SUCCESS;
    }
    match (flag_value(&args, "--input"), flag_value(&args, "--output")) {
        (Some(input), Some(output)) => run(Path::new(input), Path::new(output)),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}
