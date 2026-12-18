use ara1431::json::{get_num, input_from_json};
use ara1431::nucleo::{demo, grafico_svg, simulate, DEMO};
use ara1431::web::PAGE;
use std::collections::BTreeSet;

#[test]
fn demo_reaches_target() {
    let r = demo();
    assert_eq!(r.verdict, "v_reached");
    assert!(r.centuries > 5 && r.centuries < 60, "centuries={}", r.centuries);
    assert!((r.final_temp - 282.0).abs() < 0.1);
    assert!(r.final_pressure > DEMO.pressure_kpa);
}

#[test]
fn demo_deterministic() {
    let (a, b) = (demo(), demo());
    assert_eq!(a.centuries, b.centuries);
    assert_eq!(a.series, b.series);
}

#[test]
fn warming_is_sum_of_levers() {
    assert!((demo().warming - 4.2).abs() < 1e-9);
}

#[test]
fn stalled_without_levers() {
    let mut inp = DEMO;
    inp.ghg_k_century = 0.0;
    inp.albedo_k_century = 0.0;
    let r = simulate(&inp).unwrap();
    assert_eq!(r.verdict, "v_stalled");
    assert_eq!(r.centuries, -1);
    assert!((r.gap_left - 42.0).abs() < 1e-9);
}

#[test]
fn slow_beyond_horizon() {
    let mut inp = DEMO;
    inp.ghg_k_century = 0.2;
    inp.albedo_k_century = 0.0;
    inp.max_centuries = 5.0;
    let r = simulate(&inp).unwrap();
    assert_eq!(r.verdict, "v_slow");
    assert!(r.final_temp > DEMO.start_temp_k);
}

#[test]
fn stronger_levers_are_faster() {
    let mut inp = DEMO;
    inp.ghg_k_century = 10.0;
    assert!(simulate(&inp).unwrap().centuries < demo().centuries);
}

#[test]
fn validation() {
    let mut inp = DEMO;
    inp.start_temp_k = 100.0;
    assert!(simulate(&inp).is_err());
    let mut inp = DEMO;
    inp.max_centuries = 0.0;
    assert!(simulate(&inp).is_err());
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("ARA 1431"));
}

#[test]
fn json_reader() {
    assert_eq!(get_num("{\"a\": 3.5}", "a"), Some(3.5));
    let inp = input_from_json(
        "{\"start_temp_k\":240,\"target_temp_k\":282,\"pressure_kpa\":6,\"ghg_k_century\":3.4,\"albedo_k_century\":0.8,\"pressure_gain\":2.5,\"max_centuries\":60}",
    ).unwrap();
    assert_eq!(inp.target_temp_k, 282.0);
    assert!(input_from_json("{}").is_err());
}

fn dict_keys(lang: &str) -> BTreeSet<String> {
    let pat = format!("\"{lang}\": {{");
    let start = PAGE.find(&pat).unwrap_or_else(|| panic!("missing {lang}")) + pat.len();
    let end = PAGE[start..].find('}').unwrap() + start;
    PAGE[start..end]
        .split('"')
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit()))
        .map(|s| s.to_string())
        .collect()
}

#[test]
fn trilingual_dictionaries_same_keys() {
    let (en, pt, es) = (dict_keys("en"), dict_keys("pt"), dict_keys("es"));
    assert_eq!(en, pt);
    assert_eq!(en, es);
    assert!(en.len() > 25, "keys={}", en.len());
}

#[test]
fn selector_and_default_english() {
    for token in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                  "localStorage.getItem(\"ara1431-lang\")||\"en\"", "<html lang=\"en\">"] {
        assert!(PAGE.contains(token), "missing {token}");
    }
}

#[test]
fn readmes_link_each_other() {
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{name} lacks {other}");
        }
    }
}
