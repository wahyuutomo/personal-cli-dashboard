fn main() -> anyhow::Result<()> {
    let args = cli_dashboard::app::Args::parse_from(std::env::args().skip(1)).map_err(anyhow::Error::msg)?;
    cli_dashboard::app::run(args)
}
