//! CLI of ARA 1763 Fencing Bout Notebook: demo, analyze, grafico, serve, --version.
use ara1763::grafico::grafico_svg;
use ara1763::nucleo::{analyze, demo_bout, parse_input, Bout, Report};
use ara1763::web::serve;
use std::process::ExitCode;

fn print_report(b: &Bout, r: &Report) {
    println!("score {}–{} to {} | touches needed: you {}, opponent {}",
             b.score_you, b.score_opponent, b.target, r.needed_you, r.needed_opponent);
    println!("attack {}/{} ({:.0}%) | parry-riposte {}/{} ({:.0}%) | riposte {}/{} ({:.0}%)",
             b.landed_attacks, b.attacks, r.rates[0],
             b.landed_parries, b.parries, r.rates[1],
             b.landed_ripostes, b.ripostes, r.rates[2]);
    println!("efficiency {:.0}% | tempo {} | win chance {:.0}% (heuristic)",
             r.efficiency, r.tempo, r.win_chance);
    println!("best action {} | next tactic {}", r.best_action, r.recommendation);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1763 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => {
            println!("ARA 1763 — Fencing Bout Notebook (demo, 2026-12-18)");
            let b = demo_bout();
            print_report(&b, &analyze(&b));
            println!("Check mask, glove and weapon before every bout.");
            ExitCode::SUCCESS
        }
        Some("analyze") => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1763 analyze <file.json>");
                return ExitCode::FAILURE;
            };
            match std::fs::read_to_string(path) {
                Ok(text) => {
                    let b = parse_input(&text);
                    if args.iter().any(|x| x == "--json") {
                        println!("{}", ara1763::nucleo::report_json(&b, &analyze(&b)));
                    } else {
                        print_report(&b, &analyze(&b));
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => { eprintln!("cannot read {}: {}", path, e); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => match std::fs::write(path, &svg) {
                    Ok(()) => { println!("wrote {}", path); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
                },
                None => { print!("{}", svg); ExitCode::SUCCESS }
            }
        }
        Some("serve") => match serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
        },
        _ => {
            eprintln!("usage: ara1763 <demo|analyze <file.json>|grafico [out.svg]|serve|--version>");
            ExitCode::FAILURE
        }
    }
}
