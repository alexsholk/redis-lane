use eyre::Result;
use indicatif::{ProgressBar, ProgressStyle};
use redis::Connection;

use crate::format::fmt_bytes;

#[derive(Debug, Default)]
pub(crate) struct Stats {
    pub(crate) key_count: u64,
    pub(crate) total_size: u64,
    pub(crate) pattern: String,
}

impl Stats {
    fn new(pattern: &str) -> Self {
        Stats {
            pattern: pattern.to_string(),
            ..Default::default()
        }
    }

    pub(crate) fn avg_size(&self) -> f64 {
        if self.key_count == 0 {
            return 0.0;
        }
        self.total_size as f64 / self.key_count as f64
    }
}

pub(crate) fn scan_pattern(
    pattern: &str,
    conn: &mut Connection,
    batch_size: u64,
    samples: u64,
) -> Result<Stats> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::with_template("{spinner:.green} Scanning {prefix:.cyan}: {msg}")
            .unwrap()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
    );
    pb.set_prefix(pattern.to_string());
    pb.enable_steady_tick(std::time::Duration::from_millis(80));

    let mut stats = Stats::new(pattern);
    let mut cursor = 0;

    loop {
        let (new_cursor, keys): (u64, Vec<String>) = redis::cmd("SCAN")
            .arg(cursor)
            .arg("COUNT")
            .arg(batch_size)
            .arg("MATCH")
            .arg(pattern)
            .query(conn)?;

        if !keys.is_empty() {
            let mut pipe = redis::pipe();
            for k in &keys {
                pipe.cmd("MEMORY")
                    .arg("USAGE")
                    .arg(k)
                    .arg("SAMPLES")
                    .arg(samples);
            }

            let mem_values: Vec<Option<u64>> = pipe.query(conn)?;

            for mem in mem_values.iter() {
                stats.key_count += 1;
                stats.total_size += mem.unwrap_or(0);
            }

            pb.set_message(format!(
                "keys: {}  total: {}  avg: {}",
                stats.key_count,
                fmt_bytes(stats.total_size),
                fmt_bytes(stats.avg_size() as u64),
            ));
        }

        cursor = new_cursor;
        if cursor == 0 {
            break;
        }
    }

    pb.finish_with_message(format!(
        "keys: {}  total: {}  avg: {}",
        stats.key_count,
        fmt_bytes(stats.total_size),
        fmt_bytes(stats.avg_size() as u64),
    ));

    Ok(stats)
}
