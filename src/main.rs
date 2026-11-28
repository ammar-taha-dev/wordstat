use std::io::{self, Read};
use std::process::ExitCode;

const USAGE: &str = "usage: wordstat [--top N] [FILE]\nReads FILE, or stdin if FILE is omitted.";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<String, String> {
    let mut top: Option<usize> = None;
    let mut path: Option<String> = None;
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--top" => {
                let v = it.next().ok_or("--top needs a value")?;
                top = Some(v.parse().map_err(|_| format!("invalid --top value: {v}"))?);
            }
            "-h" | "--help" => return Ok(format!("{USAGE}\n")),
            _ if path.is_none() => path = Some(arg),
            _ => return Err(format!("unexpected argument: {arg}")),
        }
    }

    let text = match path {
        Some(p) => std::fs::read_to_string(&p).map_err(|e| format!("cannot read {p}: {e}"))?,
        None => {
            let mut s = String::new();
            io::stdin().read_to_string(&mut s).map_err(|e| e.to_string())?;
            s
        }
    };

    let s = wordstat::stats(&text);
    let mut out = format!("lines: {}\nwords: {}\nchars: {}\n", s.lines, s.words, s.chars);
    if let Some(n) = top {
        for (w, c) in wordstat::top_words(&text, n) {
            out.push_str(&format!("{c:>6} {w}\n"));
        }
    }
    Ok(out)
}
