use crate::scan::Stats;

pub(crate) fn table(stats: &[Stats]) {
    let rows: Vec<[String; 4]> = stats
        .iter()
        .map(|s| {
            [
                s.pattern.clone(),
                s.key_count.to_string(),
                fmt_bytes(s.total_size),
                fmt_bytes(s.avg_size() as u64),
            ]
        })
        .collect();

    let headers = ["Pattern", "Keys", "Total size", "Avg size"];
    let mut col_widths = headers.map(|h| h.len());
    for row in &rows {
        for (i, cell) in row.iter().enumerate() {
            col_widths[i] = col_widths[i].max(cell.len());
        }
    }

    let sep: String = col_widths
        .iter()
        .map(|&w| "-".repeat(w + 2))
        .collect::<Vec<_>>()
        .join("+");

    let sep = format!("+{}+", sep);

    let fmt_row = |cells: &[&str; 4]| {
        let cols: String = cells
            .iter()
            .enumerate()
            .map(|(i, cell)| format!(" {:width$} ", cell, width = col_widths[i]))
            .collect::<Vec<_>>()
            .join("|");
        format!("|{}|", cols)
    };

    println!("{sep}");
    println!("{}", fmt_row(&headers));
    println!("{sep}");

    for row in &rows {
        println!("{}", fmt_row(&row.each_ref().map(|s| s.as_str())));
    }

    println!("{sep}");
}

pub(crate) fn fmt_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{bytes} B")
    }
}
