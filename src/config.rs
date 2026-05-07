use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub(crate) struct Args {
    #[arg(long, required = true, help = "Redis URL")]
    pub(crate) url: String,

    #[arg(long = "pattern", short = 'p', required = true, help = "Patterns to match")]
    pub(crate) patterns: Vec<String>,

    #[arg(long, default_value_t = 1000, help = "SCAN batch size")]
    pub(crate) scan_batch_size: u64,

    #[arg(long, default_value_t = 5, help = "MEMORY USAGE samples")]
    pub(crate) memory_usage_samples: u64,
}
