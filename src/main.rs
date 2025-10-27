use std::default;

use clap::Parser;
use clap_derive::Subcommand;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commnands,
}
// ここでサブコマンドをまとめておく.Enumとして。
#[derive(Subcommand, Clone)]
enum Commnands {
    ID,
    Category,
    List,
    // #[arg(short, long)]
    Add,
}

fn main() {
    let args = Cli::parse();
    match args.command {
        Commnands::Add => println!("add!"),
        Commnands::Category | Commnands::ID | Commnands::List => println!("other!"),
    }
}
