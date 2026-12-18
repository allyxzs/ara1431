//! Minimal flat-JSON number reader (std only) for CLI/API inputs.

pub fn get_num(text: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{key}\"");
    let start = text.find(&pat)? + pat.len();
    let rest = text[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (i, c) in rest.char_indices() {
        if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E') {
            end = i + c.len_utf8();
        } else { break; }
    }
    if end == 0 { None } else { rest[..end].parse().ok() }
}

pub fn input_from_json(text: &str) -> Result<crate::nucleo::Input, String> {
    let g = |k: &str| get_num(text, k).ok_or_else(|| format!("missing {k}"));
    Ok(crate::nucleo::Input {
        start_temp_k: g("start_temp_k")?,
        target_temp_k: g("target_temp_k")?,
        pressure_kpa: g("pressure_kpa")?,
        ghg_k_century: g("ghg_k_century")?,
        albedo_k_century: g("albedo_k_century")?,
        pressure_gain: g("pressure_gain")?,
        max_centuries: g("max_centuries")?,
    })
}
