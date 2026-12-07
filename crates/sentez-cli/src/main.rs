//! `sentez` — scriptable access to the engine. Every subcommand is one function below.
//!
//!   sentez parity [Class]                    API coverage report (what is implemented vs the Roblox API)
//!   sentez new <out.snplace> [template]      create a place from data/templates
//!   sentez run <place> [seconds]             run a place headless and print Output
//!   sentez stats <place>                     instance counts by class
//!   sentez build <place> <player-exe> <out>  pack a place into a standalone executable

use sentez_runtime::Game;
use std::path::Path;
use std::process::ExitCode;

fn parity(class: Option<&str>) -> Result<(), String> {
    let r = sentez_luau::coverage_report();
    if let Some(c) = class {
        let cov = r
            .by_class
            .get(c)
            .ok_or_else(|| format!("{c} has no scriptable functions"))?;
        println!(
            "{c}: {} implemented, {} missing",
            cov.implemented.len(),
            cov.missing.len()
        );
        cov.implemented.iter().for_each(|m| println!("  [x] {m}"));
        cov.missing.iter().for_each(|m| println!("  [ ] {m}"));
        return Ok(());
    }
    let pct = 100.0 * r.implemented_functions as f64 / r.total_functions as f64;
    println!(
        "Roblox API functions implemented: {}/{} ({pct:.1}%)",
        r.implemented_functions, r.total_functions
    );
    let mut rows: Vec<_> = r
        .by_class
        .iter()
        .filter(|(_, c)| !c.implemented.is_empty())
        .collect();
    rows.sort_by_key(|(n, _)| n.to_string());
    for (name, c) in rows {
        println!(
            "  {name:<24} {}/{}",
            c.implemented.len(),
            c.implemented.len() + c.missing.len()
        );
    }
    Ok(())
}

fn new_place(out: &str, template: Option<&str>) -> Result<(), String> {
    let all = sentez_project::templates::builtin();
    let want = template.unwrap_or("Baseplate").to_lowercase();
    let t = all
        .iter()
        .find(|t| t.name.to_lowercase() == want)
        .ok_or_else(|| format!("unknown template {want}"))?;
    let dm = sentez_project::templates::instantiate(sentez_reflection::embedded(), t)?;
    sentez_project::place::save(&dm, Path::new(out)).map_err(|e| e.to_string())?;
    println!("created {out} from template {}", t.name);
    Ok(())
}

fn run(place: &str, seconds: f64) -> Result<(), String> {
    let game = Game::from_path(Path::new(place))?;
    game.warnings.iter().for_each(|w| eprintln!("warning: {w}"));
    let n = game.start();
    eprintln!("{n} script(s) started");
    let mut printed = 0;
    let steps = (seconds * 60.0).ceil() as usize;
    for _ in 0..steps {
        game.tick(1.0 / 60.0);
        for l in game.log.since(printed) {
            println!("[{:?}] {}", l.kind, l.text);
        }
        printed = game.log.total();
    }
    Ok(())
}

fn stats(place: &str) -> Result<(), String> {
    let (dm, _) = sentez_project::place::load(sentez_reflection::embedded(), Path::new(place))
        .map_err(|e| e.to_string())?;
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for id in dm.descendants(dm.root()) {
        *counts
            .entry(dm.class(id).unwrap_or("?").to_owned())
            .or_default() += 1;
    }
    for (c, n) in counts {
        println!("{n:>6}  {c}");
    }
    Ok(())
}

fn build(place: &str, player: &str, out: &str) -> Result<(), String> {
    let json = std::fs::read(place).map_err(|e| e.to_string())?;
    sentez_project::pack::build_executable(Path::new(player), &json, Path::new(out))
        .map_err(|e| e.to_string())?;
    println!("built {out}");
    Ok(())
}

fn main() -> ExitCode {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| a.get(i).map(String::as_str);
    let result = match (arg(0), arg(1), arg(2)) {
        (Some("parity"), c, _) => parity(c),
        (Some("new"), Some(out), t) => new_place(out, t),
        (Some("run"), Some(p), s) => run(p, s.and_then(|s| s.parse().ok()).unwrap_or(5.0)),
        (Some("stats"), Some(p), _) => stats(p),
        (Some("build"), Some(p), Some(player)) => match arg(3) {
            Some(out) => build(p, player, out),
            None => Err("usage: sentez build <place> <player-exe> <out>".into()),
        },
        _ => Err("usage: sentez <parity [Class] | new <out> [template] | run <place> [seconds] | stats <place> | build <place> <player> <out>>".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sentez: {e}");
            ExitCode::FAILURE
        }
    }
}
