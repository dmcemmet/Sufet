use clap::{Parser, Subcommand};
use harness::*;
use std::fs::File;
use std::io::{BufRead, BufWriter};

#[derive(Parser)]
#[command(about = "SUFET without a window: run, inspect and test cities")]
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
        /// Go on from a save file, whether the game's or this program's.
        #[arg(long)]
        load: Option<String>,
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
    /// Draw maps for free cities and say what each offers: every land and size.
    Maps {
        /// How many of each land and size.
        #[arg(long, default_value_t = 4)]
        count: u32,
        #[arg(long, default_value_t = 1)]
        seed: u32,
        /// Sizes, with commas between.
        #[arg(long, default_value = "64,96,128,160")]
        sizes: String,
        /// Write them all on one sheet, a row for each land.
        #[arg(long)]
        image: Option<String>,
    },
    /// Say what ails a saved city.
    Inspect { file: String },
    /// Let the computer player build a town and write it down, for data/towns.
    Town {
        #[arg(long)]
        scenario: String,
        #[arg(long)]
        people: i32,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Let the computer player try to win, and print a line for each year.
    Steward {
        #[command(flatten)]
        start: Start,
        /// Play a free city on this land instead, e.g. bay or island.
        #[arg(long)]
        land: Option<String>,
        #[arg(long, default_value_t = 96)]
        size: usize,
        /// Play a mission made up for the land, with goals of its own.
        #[arg(long)]
        mission: bool,
        /// Silver at the start of a free city.
        #[arg(long, default_value_t = 6000)]
        money: i32,
        #[arg(long, default_value_t = 12)]
        years: u64,
        /// What kind of player: careful, thorough (uses everything) or careless.
        #[arg(long, default_value = "careful")]
        manner: String,
        #[arg(long)]
        level: Option<String>,
        /// Go on after the goals are met, and say at the end what was used.
        #[arg(long)]
        coverage: bool,
        /// Write the orders given as a script that `run` can replay.
        #[arg(long)]
        script: Option<String>,
        #[arg(long)]
        save: Option<String>,
    },
    /// Make up missions for new maps, let the computer player try them all, and
    /// print how each city fared.
    Missions {
        /// How many for each kind of land.
        #[arg(long, default_value_t = 4)]
        count: u64,
        /// The first seed.
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value_t = 16)]
        years: u64,
        #[arg(long, default_value = "careful")]
        manner: String,
    },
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
        Task::Run { start, load, script, then, metrics, trace, verbose, fast, save } => {
            let mut s = input(Session::new(&start.scenario, start.seed));
            if let Some(p) = load {
                let bytes = input(std::fs::read(&p).map_err(|e| format!("{p}: {e}")));
                s.world = input(
                    ui::save::unpack(&s.defs, &bytes).map(|r| r.1).or_else(|_| sim::World::load(&s.defs, &bytes)),
                );
            }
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
                input(std::fs::write(&p, s.world.save(&s.defs)).map_err(|e| format!("{p}: {e}")));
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
        Task::Missions { count, seed, years, manner } => {
            let manner = input(steward::Manner::named(&manner));
            let trials = input(harness::trials::all(seed..seed + count, years, manner));
            for t in &trials {
                println!("{t}");
            }
            let won = trials.iter().filter(|t| t.won.is_some()).count();
            let well = trials.iter().filter(|t| t.ills().is_empty()).count();
            println!("{won} of {} won, {well} cities in good health", trials.len());
        }
        Task::Town { scenario, people, out } => {
            let mut s = input(Session::bare(&scenario, 1));
            // Somebody else has paid, and nobody disturbs them.
            (s.world.city.money, s.world.city.start_money) = (60_000, 60_000);
            s.world.scenario.raids.clear();
            s.world.scenario.demands.clear();
            s.world.scenario.goals.clear();
            let mut bot = steward::Steward::new(&s);
            while s.world.city.people < people && s.world.day() < 8 * sim::DAYS_PER_YEAR {
                bot.day(&mut s).expect("the rules hold");
            }
            std::fs::write(&out, s.world.town(&s.defs)).expect("write the town");
            println!("{}: {} people after {} days", out.display(), s.world.city.people, s.world.day());
        }
        Task::Steward { start, land, size, mission, money, years, manner, level, coverage, script, save } => {
            let mut s = input(match &land {
                Some(l) if mission => Session::mission(l, size, start.seed),
                Some(l) => Session::endowed(l, size, start.seed, money),
                None => Session::new(&start.scenario, start.seed),
            });
            let manner = input(steward::Manner::named(&manner));
            if let Some(l) = level {
                let level = sim::Level::ALL.iter().copied().find(|x| x.label().eq_ignore_ascii_case(&l));
                let level = input(level.ok_or(format!("no level '{l}'")));
                s.command(sim::Command::Level { level }).expect("any level will do");
            }
            let mut bot = steward::Steward::with(&s, manner);
            println!("town at {:?}", bot.site);
            let mut before = s.coverage.events.clone();
            let mut wants = s.coverage.wants.clone();
            for y in 1..=years {
                let r = bot.play(&mut s, 1);
                let c = &s.world.city;
                let goals: Vec<String> =
                    s.world.progress(&s.defs).iter().map(|g| format!("{} {}/{}", g.0, g.1, g.2)).collect();
                println!(
                    "year {y}: people {} money {} mood {} jobless {}% | {}",
                    c.people,
                    c.money,
                    c.mood,
                    s.world.jobless_percent(),
                    goals.join(", ")
                );
                if coverage {
                    // What happened this year, but for daily business.
                    const DULL: [&str; 9] = [
                        "NewMonth",
                        "NewYear",
                        "TaxPaid",
                        "ShipArrived",
                        "ShipLeft",
                        "Placed",
                        "Imported",
                        "Exported",
                        "Settled",
                    ];
                    let now = s.coverage.events.clone();
                    let news = now.iter().filter(|e| !DULL.contains(e.0));
                    let news = news.map(|(k, n)| (k, n - before.get(k).unwrap_or(&0))).filter(|e| e.1 > 0);
                    let news: Vec<String> = news.map(|(k, n)| format!("{k} {n}")).collect();
                    println!("    {}", news.join(", "));
                    before = now;
                    let now = s.coverage.wants.clone();
                    let w = now.iter().map(|(k, n)| (n - wants.get(k).unwrap_or(&0), k)).filter(|e| e.0 > 50);
                    let w: Vec<String> = w.map(|(n, k)| format!("{k} {n}")).collect();
                    println!("    house-days without: {}", w.join(", "));
                    wants = now;
                    let l = &c.last_year;
                    println!(
                        "    jobs {}/{}, taxes {} exports {} mint {} | imports {} wages {} building {} army {} interest {}",
                        c.jobs,
                        c.workforce,
                        l.taxes,
                        l.exports,
                        l.mint,
                        l.imports,
                        l.wages,
                        l.building,
                        l.army,
                        l.interest
                    );
                }
                match r {
                    Ok(false) if s.world.city.over => break,
                    Ok(false) => {}
                    Ok(true) => {
                        println!("won");
                        if !coverage {
                            break;
                        }
                    }
                    Err(f) => fail(f),
                }
            }
            if coverage {
                print!("{}", s.coverage.report(&s.defs));
            }
            if let Some(p) = script {
                input(std::fs::write(&p, s.script()).map_err(|e| format!("{p}: {e}")));
            }
            if let Some(p) = save {
                input(std::fs::write(&p, s.world.save(&s.defs)).map_err(|e| format!("{p}: {e}")));
            }
            println!("tick {} hash {:016x}", s.world.tick, s.world.hash());
        }
        Task::Inspect { file } => {
            let d = input(data::defs());
            let bytes = input(std::fs::read(&file).map_err(|e| format!("{file}: {e}")));
            let w = input(sim::World::load(&d, &bytes).map_err(|e| format!("{file}: {e:?}")));
            print!("{}", inspect::report(&w, &d));
        }
        Task::Maps { count, seed, sizes, image } => {
            let sizes: Vec<usize> =
                sizes.split(',').map(|n| input(n.parse().map_err(|e| format!("{n}: {e}")))).collect();
            let maps = harness::atlas::atlas(&sizes, seed, count);
            maps.iter().for_each(|m| println!("{m}"));
            let good = maps.iter().filter(|m| m.good()).count();
            println!("{good} of {} are good land for a city", maps.len());
            if let Some(file) = image {
                input(harness::atlas::sheet(&maps, sizes.len() * count as usize).save(file).map_err(|e| e.to_string()));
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
