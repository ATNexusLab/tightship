//! Builds the context and usage gauges.

use super::{Segment, paint};
use crate::status::input::Usage;
use jiff::{Timestamp, tz::TimeZone};

pub(super) fn row(usage: &Usage) -> Vec<Segment> {
    let mut row = Vec::new();
    if let Some(context) = &usage.context {
        let tokens = context
            .tokens
            .map(|(input, size)| format!("{}/{}", compact(input), compact(size)))
            .unwrap_or_default();
        row.push(Segment {
            short: None,
            ..gauge("ctx", context.percentage, tokens, 3)
        });
    }
    if let Some(reading) = &usage.limits.five_hour {
        let reset = reset(reading.resets_at, "%H:%M");
        row.push(gauge("5h", reading.percentage, reset, 5));
    }
    if let Some(reading) = &usage.limits.seven_day {
        let reset = reset(reading.resets_at, "%d/%m %H:%M");
        row.push(gauge("7d", reading.percentage, reset, 6));
    }
    row
}

fn gauge(label: &str, percentage: f64, detail: String, priority: u8) -> Segment {
    let rounded = percentage.round();
    let code = match rounded {
        value if value < 50.0 => "32",
        value if value < 80.0 => "33",
        _ => "31",
    };
    let filled = (rounded * 6.0 / 100.0).round().clamp(0.0, 6.0) as usize;
    let reading = format!(
        "{label} {}{} {rounded}%",
        "█".repeat(filled),
        "░".repeat(6 - filled)
    );
    if detail.is_empty() {
        return Segment::painted(code, reading, priority);
    }
    Segment {
        colored: format!("{} {}", paint(code, &reading), paint("2", &detail)),
        plain: format!("{reading} {detail}"),
        short: Some((reading.clone(), paint(code, &reading))),
        priority,
    }
}

fn compact(count: u64) -> String {
    match count {
        1_000_000.. => format!("{}M", (count as f64 / 100_000.0).round() / 10.0),
        1_000.. => format!("{}k", (count as f64 / 1_000.0).round()),
        _ => count.to_string(),
    }
}

fn reset(second: Option<i64>, format: &str) -> String {
    let Some(timestamp) = second.and_then(|second| Timestamp::from_second(second).ok()) else {
        return String::new();
    };
    timestamp
        .to_zoned_datetime(TimeZone::system())
        .strftime(format)
        .to_string()
}
