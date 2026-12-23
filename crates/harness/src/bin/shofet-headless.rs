use clap::{Parser, Subcommand};
use harness::*;
use std::fs::File;
use std::io::{BufRead, BufWriter};

#[derive(Parser)]
#[command(about = "SHOFET without a window: run, inspect and test cities")]
struct Args {
    #[command(subcommand)]
    task: Task,
}
#[derive(clap::Args)]
struct Start {
    #[arg(long, default_value = "sarepta")]
    scenario: String,
    #[arg(long, default_value_t = 7)]
    seed: u64,
}
#[derive(Subcommand)]
enum Task {
    /// Play a script, then optionally run on.
    Run {
        #[command(flatten)]
        start: Start,
        #[arg(long)]
        script: Option<String>,
        /// Extra time after the script, e.g. 2y or 3m.
        #[arg(long)]
        then: Option<String>,
        #[arg(long)]
        metrics: Option<String>,
        #[arg(long)]
        trace: Option<String>,
        /// Print every answer, not only failures.
        #[arg(short, long)]
        verbose: bool,
        /// Skip the daily invariant checks.
        #[arg(long)]
        fast: bool,
        /// Write the final city to a save file.
        #[arg(long)]
        save: Option<String>,
    },
    /// Answer JSON lines on stdin until it closes.
    Serve {
        #[command(flatten)]
        start: Start,
    },
    /// Check the data files and maps.
    Check,
}

fn fail(f: Failure) -> ! {
    eprintln!("{}", f.message);
    std::process::exit(f.code)
}
fn input<T>(r: Result<T, String>) -> T {
    r.unwrap_or_else(|message| fail(Failure { code: 2, message }))
}
fn create(p: &str) -> Box<dyn std::io::Write> {
    if let Some(d) = std::path::Path::new(p).parent() {
        let _ = std::fs::create_dir_all(d);
    }
    Box::new(BufWriter::new(input(File::create(p).map_err(|e| format!("{p}: {e}")))))
}

fn main() {
    match Args::parse().task {
        Task::Run { start, script, then, metrics, trace, verbose, fast, save } => {
            let mut s = input(Session::new(&start.scenario, start.seed));
            s.check = !fast;
            s.metrics = metrics.as_deref().map(create);
            s.trace = trace.as_deref().map(create);
            if let Some(p) = script {
                let text = input(std::fs::read_to_string(&p).map_err(|e| format!("{p}: {e}")));
                for (n, l) in text.lines().enumerate().filter(|(_, l)| l.starts_with('{')) {
                    match s.line(l) {
                        Ok(v) => {
                            if verbose
                                || v["ok"] == false
                                || l.contains("query")
                                || l.contains("\"shot\"")
                                || l.contains("map")
                            {
                                println!("{}: {v}", n + 1);
                            }
                        }
                        Err(f) => fail(Failure { code: f.code, message: format!("{p}:{}: {}", n + 1, f.message) }),
                    }
                }
            }
            if let Some(t) = then {
                let ticks = input(duration(&t).ok_or(format!("bad duration '{t}'")));
                if let Err(f) = s.run(ticks) {
                    fail(f)
                }
            }
            if let Some(p) = save {
                input(std::fs::write(&p, s.world.save()).map_err(|e| format!("{p}: {e}")));
            }
            println!("tick {} hash {:016x}", s.world.tick, s.world.hash());
        }
        Task::Serve { start } => {
            let mut s = input(Session::new(&start.scenario, start.seed));
            for l in std::io::stdin().lock().lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()) {
                match s.line(&l) {
                    Ok(v) => println!("{v}"),
                    Err(f) => println!(
                        "{}",
                        serde_json::json!({"ok": false, "tick": s.world.tick, "code": f.code, "error": f.message})
                    ),
                }
            }
        }
        Task::Check => {
            let d = input(data::defs());
            for sc in input(data::scenarios()) {
                let m = input(data::map(&sc.id));
                println!("{}: {}x{} tiles, {} shoals", sc.id, m.w, m.h, m.shoals.len());
            }
            println!("{} buildings, {} house tiers: all valid", d.buildings.len(), d.tiers.len());
        }
    }
}
