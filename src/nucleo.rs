//! ARA 1431 Terraforming Sandbox — one-box climate core (std only).

#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub start_temp_k: f64,
    pub target_temp_k: f64,
    pub pressure_kpa: f64,
    pub ghg_k_century: f64,
    pub albedo_k_century: f64,
    pub pressure_gain: f64,
    pub max_centuries: f64,
}

pub const DEMO: Input = Input {
    start_temp_k: 240.0, target_temp_k: 282.0, pressure_kpa: 6.0,
    ghg_k_century: 3.4, albedo_k_century: 0.8, pressure_gain: 2.5,
    max_centuries: 60.0,
};

#[derive(Clone, Debug)]
pub struct Result {
    pub centuries: i64,          // -1 when the target is not reached
    pub final_temp: f64,
    pub final_pressure: f64,
    pub warming: f64,            // initial K per century
    pub gap_left: f64,
    pub verdict: &'static str,
    pub series: Vec<(i64, f64)>, // (century, temp K) sampled
}

fn check(name: &str, v: f64, lo: f64, hi: f64) -> std::result::Result<(), String> {
    if v.is_nan() || v < lo || v > hi {
        Err(format!("{name} must be between {lo} and {hi}"))
    } else { Ok(()) }
}

pub fn simulate(inp: &Input) -> std::result::Result<Result, String> {
    check("start_temp_k", inp.start_temp_k, 180.0, 300.0)?;
    check("target_temp_k", inp.target_temp_k, 240.0, 320.0)?;
    check("pressure_kpa", inp.pressure_kpa, 0.0, 120.0)?;
    check("ghg_k_century", inp.ghg_k_century, 0.0, 12.0)?;
    check("albedo_k_century", inp.albedo_k_century, 0.0, 6.0)?;
    check("pressure_gain", inp.pressure_gain, 0.0, 10.0)?;
    check("max_centuries", inp.max_centuries, 1.0, 200.0)?;
    let warming = inp.ghg_k_century + inp.albedo_k_century;
    let horizon = inp.max_centuries.round() as i64;
    let mut temp = inp.start_temp_k;
    let mut pressure = inp.pressure_kpa;
    let mut series = vec![(0, temp)];
    let mut reached: i64 = if temp >= inp.target_temp_k { 0 } else { -1 };
    for century in 1..=horizon {
        // Diminishing returns: each century closes a shrinking share of the
        // remaining gap, so the last degrees are the slowest.
        let gap = (inp.target_temp_k - temp).max(0.0);
        let step = warming * (0.35 + 0.65 * (gap / (gap + 25.0)));
        temp += step.min(gap.max(step * 0.0) + if gap > 0.0 { gap } else { 0.0 });
        if temp > inp.target_temp_k { temp = inp.target_temp_k; }
        pressure += inp.pressure_gain;
        if century % 5 == 0 || century == horizon { series.push((century, temp)); }
        if reached < 0 && temp >= inp.target_temp_k - 0.05 {
            reached = century;
            temp = inp.target_temp_k;
            break;
        }
    }
    if reached >= 0 && series.last().map(|s| s.0) != Some(reached) {
        series.push((reached, temp));
    }
    let verdict = if warming <= 0.0 && reached < 0 {
        "v_stalled"
    } else if reached >= 0 {
        "v_reached"
    } else {
        "v_slow"
    };
    Ok(Result {
        centuries: reached,
        final_temp: temp,
        final_pressure: pressure,
        warming,
        gap_left: (inp.target_temp_k - temp).max(0.0),
        verdict,
        series,
    })
}

pub fn demo() -> Result { simulate(&DEMO).expect("demo input is valid") }

pub fn grafico_svg() -> String {
    let r = demo();
    let max_c = r.series.last().map(|s| s.0).unwrap_or(1).max(1) as f64;
    let pts: Vec<String> = r.series.iter().map(|(c, t)| {
        let x = 80.0 + 700.0 * (*c as f64) / max_c;
        let y = 330.0 - 250.0 * ((t - 220.0) / 80.0).clamp(0.0, 1.0);
        format!("{x:.1},{y:.1}")
    }).collect();
    let target_y = 330.0 - 250.0 * ((DEMO.target_temp_k - 220.0) / 80.0);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 860 400\">\
<rect width=\"860\" height=\"400\" rx=\"24\" fill=\"#0b0f16\"/>\
<text x=\"24\" y=\"38\" fill=\"#f1f5f9\" font=\"700 21px system-ui\">ARA 1431 — warming curve (demo, K per century)</text>\
<line x1=\"80\" y1=\"{target_y:.1}\" x2=\"780\" y2=\"{target_y:.1}\" stroke=\"#a3e635\" stroke-dasharray=\"7 6\" stroke-width=\"2\"/>\
<text x=\"786\" y=\"{:.1}\" fill=\"#a3e635\" font=\"600 14px system-ui\">282 K</text>\
<polyline points=\"{}\" fill=\"none\" stroke=\"#34d399\" stroke-width=\"5\" stroke-linejoin=\"round\"/>\
<text x=\"80\" y=\"368\" fill=\"#94a3b8\" font=\"600 14px system-ui\">century 0</text>\
<text x=\"700\" y=\"368\" fill=\"#94a3b8\" font=\"600 14px system-ui\">century {}</text></svg>\n",
        target_y + 5.0, pts.join(" "), r.series.last().map(|s| s.0).unwrap_or(0))
}
