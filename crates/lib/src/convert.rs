#[inline]
pub fn bool_to_str(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

/// Renders a number the way the client-side behavior writes it back: without a
/// trailing `.0`, so `50` stays `50` in the markup and in the form data.
#[inline]
pub fn number_to_string(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// The percentage `value` takes between `min` and `max`, clamped to the track.
#[inline]
pub fn percentage(value: f64, min: f64, max: f64) -> f64 {
    if max <= min {
        0.0
    } else {
        (((value - min) / (max - min)) * 100.0).clamp(0.0, 100.0)
    }
}

/// The number of UTF-16 code units in `value` — the length a browser counts for
/// `maxlength`, which is what the character count has to agree with.
#[inline]
pub fn utf16_len(value: &str) -> usize {
    value.chars().map(char::len_utf16).sum()
}

/// Formats a number of bytes with a decimal unit and three significant digits,
/// as `wa-format-bytes` does: `1.5 MB`, `12 kB`, `100 B`.
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "kB", "MB", "GB", "TB", "PB"];

    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }

    let factor = match value {
        value if value >= 100.0 => 1.0,
        value if value >= 10.0 => 10.0,
        _ => 100.0,
    };
    let rounded = (value * factor).round() / factor;

    format!("{} {}", number_to_string(rounded), UNITS[unit])
}
