mod mod_file {
    include!("mod.rs");
}
use clap::Parser;
use mod_file::modules::definition::Cli;
use mod_file::modules::proxy::start_proxy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    println!(
        "Starting Gotham with target: {:?}, output: {}",
        cli.target, cli.output
    );
    start_proxy(cli.port, cli.target, cli.output).await?;

    Ok(())
}
