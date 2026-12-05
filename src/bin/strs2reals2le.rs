use std::io;
use std::process::ExitCode;

use rs_strs2reals2le::Config;

fn io_config() -> impl FnOnce() -> Result<Config, io::Error> {
    || Ok(Config::default())
}

fn io_main() -> impl FnOnce() -> Result<(), io::Error> {
    || {
        let cfg: Config = io_config()()?;
        cfg.stdin2reals2le2stdout()
    }
}

fn sub() -> Result<(), io::Error> {
    io_main()()
}

fn main() -> ExitCode {
    sub().map(|_| ExitCode::SUCCESS).unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}
