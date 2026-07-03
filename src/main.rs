use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use rmerge::{format_ranges, merge, parse_text, Summary};

const USAGE: &str = "\
rmerge - merge overlapping numeric ranges

Usage:
  rmerge --in <file> [--out <file>] [--summary]

Options:
  --in <file>    input file, one range per line
  --out <file>   write merged ranges to a file instead of stdout
  --summary      print a one-line summary to stderr
  -h, --help     show this help
";

struct Args {
    input: PathBuf,
    output: Option<PathBuf>,
    summary: bool,
}

fn parse_args<I: Iterator<Item = String>>(mut argv: I) -> Result<Args, String> {
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut summary = false;

    while let Some(arg) = argv.next() {
        match arg.as_str() {
            "--in" => {
                let value = argv.next().ok_or("--in needs a file path")?;
                input = Some(PathBuf::from(value));
            }
            "--out" => {
                let value = argv.next().ok_or("--out needs a file path")?;
                output = Some(PathBuf::from(value));
            }
            "--summary" => summary = true,
            "-h" | "--help" => return Err(USAGE.to_string()),
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    let input = input.ok_or("missing --in <file>")?;
    Ok(Args { input, output, summary })
}

fn run(args: Args) -> Result<(), String> {
    let text = fs::read_to_string(&args.input)
        .map_err(|err| format!("cannot read {}: {err}", args.input.display()))?;
    let parsed = parse_text(&text).map_err(|err| format!("{}: {err}", args.input.display()))?;
    let merged = merge(parsed.clone());
    let rendered = format_ranges(&merged);

    match &args.output {
        Some(path) => fs::write(path, &rendered)
            .map_err(|err| format!("cannot write {}: {err}", path.display()))?,
        None => print!("{rendered}"),
    }

    if args.summary {
        eprintln!("{}", Summary::new(&parsed, &merged));
    }
    Ok(())
}

fn main() -> ExitCode {
    let args = match parse_args(env::args().skip(1)) {
        Ok(args) => args,
        Err(message) => {
            if message == USAGE {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            eprintln!("{message}");
            eprintln!("try rmerge --help");
            return ExitCode::from(2);
        }
    };

    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(1)
        }
    }
}
