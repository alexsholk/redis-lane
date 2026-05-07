mod config;
mod format;
mod scan;

use crate::format::table;
use crate::scan::{Stats, scan_pattern};
use clap::Parser;
use config::Args;
use eyre::{Result, eyre};

fn main() -> Result<()> {
    rustls::crypto::ring::default_provider()
        .install_default()
        .map_err(|e| eyre!("failed to install default crypto provider: {:?}", e))?;

    let args = Args::parse();
    let mut conn = redis::Client::open(args.url.as_str())?.get_connection()?;

    let mut stats: Vec<Stats> = Vec::with_capacity(args.patterns.len());

    for pattern in args.patterns.iter() {
        stats.push(scan_pattern(pattern, &mut conn, args.scan_batch_size, args.memory_usage_samples)?);
    }

    table(stats.as_ref());

    Ok(())
}
