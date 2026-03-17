use anyhow::Result;
use plotters::prelude::*;
use std::collections::HashMap;
use std::path::PathBuf;

use crate::models::{ProcessSample, RootConfig};

const LABEL_NAME_MAX_CHARS: usize = 28;

fn truncate_middle(text: &str, max_chars: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text.to_string();
    }
    if max_chars <= 3 {
        return "...".to_string();
    }

    let keep = max_chars - 3;
    let head = keep / 2 + keep % 2;
    let tail = keep / 2;
    let left: String = chars.iter().take(head).collect();
    let right: String = chars.iter().skip(chars.len().saturating_sub(tail)).collect();
    format!("{}...{}", left, right)
}

fn smart_label(raw: &str) -> String {
    if let Some(idx) = raw.rfind(" (pid=") {
        let name = &raw[..idx];
        let suffix = &raw[idx..];
        let short_name = truncate_middle(name, LABEL_NAME_MAX_CHARS);
        return format!("{}{}", short_name, suffix);
    }
    truncate_middle(raw, LABEL_NAME_MAX_CHARS)
}

pub fn save_visualizations(samples: &[ProcessSample], cfg: &RootConfig, poll_interval_sec: u64) -> Result<Vec<PathBuf>> {
    let mut totals: HashMap<String, (f32, f32, f32, f32, f32)> = HashMap::new();

    for s in samples.iter().filter(|x| x.is_high_power) {
        let key = format!("{} (pid={})", s.name, s.pid);
        let entry = totals.entry(key).or_insert((0.0, 0.0, 0.0, 0.0, 0.0));
        entry.0 += s.power_score * poll_interval_sec as f32;
        entry.1 += s.cpu_norm * poll_interval_sec as f32;
        entry.2 += s.memory_norm * poll_interval_sec as f32;
        entry.3 += s.disk_read_norm * poll_interval_sec as f32;
        entry.4 += s.disk_write_norm * poll_interval_sec as f32;
    }

    let mut rows: Vec<_> = totals.into_iter().collect();
    rows.sort_by(|a, b| b.1.0.partial_cmp(&a.1.0).unwrap_or(std::cmp::Ordering::Equal));

    let top_n = cfg.visualization.top_n;
    let min_score = cfg.visualization.min_energy_score;
    rows.truncate(top_n);
    rows.retain(|(_, v)| v.0 >= min_score);
    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let out_dir = PathBuf::from(&cfg.visualization.output_dir);
    std::fs::create_dir_all(&out_dir)?;

    let top_path = out_dir.join("high_power_processes_top.png");
    draw_top_chart(&top_path, &rows)?;

    let breakdown_path = out_dir.join("high_power_processes_breakdown.png");
    draw_breakdown_chart(&breakdown_path, &rows)?;

    Ok(vec![top_path, breakdown_path])
}

fn draw_top_chart(path: &PathBuf, rows: &[(String, (f32, f32, f32, f32, f32))]) -> Result<()> {
    let plot_rows: Vec<(String, (f32, f32, f32, f32, f32))> = rows.iter().cloned().rev().collect();
    let root = BitMapBackend::new(path, (2200, 1300)).into_drawing_area();
    root.fill(&WHITE)?;
    let max_v = plot_rows.iter().map(|(_, v)| v.0).fold(0.0f32, f32::max).max(0.1);
    let n = plot_rows.len() as i32;
    let mut chart = ChartBuilder::on(&root)
        .caption("Top High-Power Processes", ("sans-serif", 52))
        .margin(30)
        .x_label_area_size(70)
        .y_label_area_size(700)
        .build_cartesian_2d(0f32..(max_v * 1.1), 0i32..n)?;

    chart
        .configure_mesh()
        .x_label_style(("sans-serif", 24).into_font())
        .y_label_style(("sans-serif", 22).into_font())
        .y_labels(plot_rows.len())
        .y_label_formatter(&|y| {
            let idx = (*y).clamp(0, n.saturating_sub(1)) as usize;
            if idx < plot_rows.len() {
                smart_label(&plot_rows[idx].0)
            } else {
                String::new()
            }
        })
        .x_desc("Accumulated Power Score")
        .disable_y_mesh()
        .draw()?;

    for (i, (_, v)) in plot_rows.iter().enumerate() {
        let y0 = i as i32;
        let y1 = y0 + 1;
        chart.draw_series(std::iter::once(Rectangle::new(
            [(0.0, y0), (v.0, y1)],
            RGBColor(42, 157, 143).filled(),
        )))?;
    }

    root.present()?;
    Ok(())
}

fn draw_breakdown_chart(path: &PathBuf, rows: &[(String, (f32, f32, f32, f32, f32))]) -> Result<()> {
    let plot_rows: Vec<(String, (f32, f32, f32, f32, f32))> = rows.iter().cloned().rev().collect();
    let root = BitMapBackend::new(path, (2400, 1500)).into_drawing_area();
    root.fill(&WHITE)?;
    let max_v = plot_rows
        .iter()
        .map(|(_, v)| v.1 + v.2 + v.3 + v.4)
        .fold(0.0f32, f32::max)
        .max(0.1);
    let n = plot_rows.len() as i32;
    let mut chart = ChartBuilder::on(&root)
        .caption("High-Power Score Breakdown by Process", ("sans-serif", 52))
        .margin(30)
        .x_label_area_size(70)
        .y_label_area_size(760)
        .build_cartesian_2d(0f32..(max_v * 1.1), 0i32..n)?;

    chart
        .configure_mesh()
        .x_label_style(("sans-serif", 24).into_font())
        .y_label_style(("sans-serif", 22).into_font())
        .y_labels(plot_rows.len())
        .y_label_formatter(&|y| {
            let idx = (*y).clamp(0, n.saturating_sub(1)) as usize;
            if idx < plot_rows.len() {
                smart_label(&plot_rows[idx].0)
            } else {
                String::new()
            }
        })
        .x_desc("Accumulated Normalized Contribution")
        .disable_y_mesh()
        .draw()?;

    let cpu_color = RGBColor(32, 99, 155);
    let mem_color = RGBColor(48, 140, 198);
    let read_color = RGBColor(80, 168, 142);
    let write_color = RGBColor(240, 180, 41);

    for (i, (_, v)) in plot_rows.iter().enumerate() {
        let y0 = i as i32;
        let y1 = y0 + 1;
        let mut left = 0.0;
        let segments = [
            (v.1, cpu_color),
            (v.2, mem_color),
            (v.3, read_color),
            (v.4, write_color),
        ];
        for (width, color) in segments {
            if width <= 0.0 {
                continue;
            }
            chart.draw_series(std::iter::once(Rectangle::new(
                [(left, y0), (left + width, y1)],
                color.filled(),
            )))?;
            left += width;
        }
    }

    chart
        .draw_series(std::iter::once(Rectangle::new(
            [(0.0, 0), (0.0, 0)],
            cpu_color.filled(),
        )))?
        .label("CPU")
        .legend(move |(x, y)| Rectangle::new([(x - 10, y - 6), (x + 10, y + 6)], cpu_color.filled()));

    chart
        .draw_series(std::iter::once(Rectangle::new(
            [(0.0, 0), (0.0, 0)],
            mem_color.filled(),
        )))?
        .label("Memory")
        .legend(move |(x, y)| Rectangle::new([(x - 10, y - 6), (x + 10, y + 6)], mem_color.filled()));

    chart
        .draw_series(std::iter::once(Rectangle::new(
            [(0.0, 0), (0.0, 0)],
            read_color.filled(),
        )))?
        .label("Disk Read")
        .legend(move |(x, y)| Rectangle::new([(x - 10, y - 6), (x + 10, y + 6)], read_color.filled()));

    chart
        .draw_series(std::iter::once(Rectangle::new(
            [(0.0, 0), (0.0, 0)],
            write_color.filled(),
        )))?
        .label("Disk Write")
        .legend(move |(x, y)| Rectangle::new([(x - 10, y - 6), (x + 10, y + 6)], write_color.filled()));

    chart
        .configure_series_labels()
        .position(SeriesLabelPosition::UpperRight)
        .label_font(("sans-serif", 26).into_font())
        .background_style(WHITE.mix(0.85))
        .border_style(BLACK)
        .draw()?;

    root.present()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_non_empty_top_and_breakdown_images() {
        let rows = vec![
            (
                "procA (pid=1)".to_string(),
                (12.0, 5.0, 3.0, 2.0, 2.0),
            ),
            (
                "procB (pid=2)".to_string(),
                (9.0, 4.0, 2.0, 2.0, 1.0),
            ),
        ];

        let dir = std::env::temp_dir().join(format!(
            "power_guard_rs_viz_test_{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("create temp dir");

        let top = dir.join("top.png");
        let breakdown = dir.join("breakdown.png");

        draw_top_chart(&top, &rows).expect("draw top chart");
        draw_breakdown_chart(&breakdown, &rows).expect("draw breakdown chart");

        let top_meta = std::fs::metadata(&top).expect("top image exists");
        let breakdown_meta = std::fs::metadata(&breakdown).expect("breakdown image exists");
        assert!(top_meta.len() > 1000);
        assert!(breakdown_meta.len() > 1000);

        let _ = std::fs::remove_file(top);
        let _ = std::fs::remove_file(breakdown);
        let _ = std::fs::remove_dir(dir);
    }
}
