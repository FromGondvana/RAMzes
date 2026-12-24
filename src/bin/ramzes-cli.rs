use ramzes::{Config, Control, NAMES, TITLE, platform, reports};
use std::{io::Write, process::ExitCode, sync::Arc};

fn main() -> ExitCode {
    match cli() {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
fn cli() -> Result<u8, Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut cfg = Config::default();
    let mut csv = None;
    while let Some(arg) = args.next() {
        let flag = arg
            .strip_prefix("--")
            .or_else(|| arg.strip_prefix('-'))
            .ok_or("expected option")?;
        let (key, inline) = flag
            .split_once('=')
            .map_or((flag, None), |(k, v)| (k, Some(v.to_owned())));
        let value = || {
            inline
                .or_else(|| args.next())
                .ok_or_else(|| format!("missing value for {arg}"))
        };
        match key {
            "version" => {
                println!("{TITLE}");
                return Ok(0);
            }
            "help" | "h" => {
                println!(
                    "{TITLE}\n-mode quick|standard|deep|custom|benchmark|info\n-mib 0 (auto) -threads {} -reserve 1024 -passes 1 -fade 60 -continuous -stop-on-error\n-block 64 -rounds 3 -csv <new file>\n-algorithms \"{}\"\n-version",
                    cfg.threads,
                    NAMES.join(",")
                );
                return Ok(0);
            }
            "mode" => cfg.mode = value()?,
            "mib" => cfg.mib = value()?.parse()?,
            "threads" => cfg.threads = value()?.parse()?,
            "reserve" => cfg.reserve = value()?.parse()?,
            "passes" => cfg.passes = value()?.parse()?,
            "fade" => cfg.fade_seconds = value()?.parse()?,
            "block" => cfg.block_kib = value()?.parse()?,
            "rounds" => cfg.rounds = value()?.parse()?,
            "continuous" | "stop-on-error" => {
                let enabled = if flag.contains('=') {
                    value()?.parse()?
                } else {
                    true
                };
                if key == "continuous" {
                    cfg.continuous = enabled
                } else {
                    cfg.stop_on_error = enabled
                }
            }
            "algorithms" => cfg.algorithms = value()?.split(',').map(|s| s.trim().into()).collect(),
            "csv" => csv = Some(value()?),
            _ => return Err(format!("unknown option {arg}").into()),
        }
    }
    if cfg.mode == "info" {
        let memory = platform::memory()?;
        let modules = platform::modules().map_err(|e| eprintln!("{e}")).ok();
        println!("{}", serde_json::json!({"memory":memory,"modules":modules}));
        return Ok(0);
    }
    let control = Arc::new(Control::default());
    let signal = control.clone();
    ctrlc::set_handler(move || signal.stop())?;
    let mut last = (0, String::new());
    let r = reports::run_with_checkpoints(cfg, &control, |r| {
        if last.0 != r.pass || last.1 != r.current {
            eprintln!("{} {}", r.pass, r.current);
            last = (r.pass, r.current.clone());
        }
    });
    println!("{}", serde_json::to_string(&r)?);
    reports::save(&r)?;
    if let Some(path) = csv {
        let bytes = reports::csv(&r)?;
        std::fs::File::create_new(path)?.write_all(&bytes)?;
    }
    Ok(if r.errors > 0 {
        1
    } else {
        match r.status.as_str() {
            "completed" => 0,
            "cancelled" => 130,
            _ => 2,
        }
    })
}
