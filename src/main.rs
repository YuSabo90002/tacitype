use clap::Parser;
use tacitype::cli::{Cli, Command};

fn main() {
    let cli = Cli::parse();
    let result = match &cli.command {
        Command::Bench(args) => tacitype::bench::run_cli(args),
        Command::Prep(args) => tacitype::corpus::run_cli(args),
        Command::Sim(args) => tacitype::sim::run_cli(args),
        Command::Eval(args) => tacitype::eval::run_cli(args),
        Command::Learn(args) => tacitype::learn::run_cli(args),
        Command::ImportLog(args) => tacitype::import_log::run_cli(args),
    };
    if let Err(err) = result {
        eprintln!("エラー: {err:#}");
        let code = if err.downcast_ref::<tacitype::bench::TooSlow>().is_some() {
            tacitype::bench::EXIT_SLOW
        } else if err.downcast_ref::<tacitype::sim::UsageError>().is_some() {
            tacitype::sim::EXIT_USAGE
        } else {
            1
        };
        std::process::exit(code);
    }
}
