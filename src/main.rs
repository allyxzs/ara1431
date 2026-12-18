use std::io::{Read, Write};
use std::net::TcpListener;
use ara1431::json::input_from_json;
use ara1431::nucleo::{demo, grafico_svg, simulate, Input, Result as SimResult, DEMO};
use ara1431::web::PAGE;

const PORT: u16 = 14310;

fn result_json(r: &SimResult) -> String {
    let centuries = if r.centuries < 0 { "\">horizon\"".to_string() } else { r.centuries.to_string() };
    let years = if r.centuries < 0 { "\">horizon\"".to_string() } else { (r.centuries * 100).to_string() };
    let rows: Vec<String> = r.series.iter()
        .filter(|(c, _)| c % 10 == 0 || Some(*c) == r.series.last().map(|s| s.0))
        .map(|(c, t)| format!("{{\"label\":\"Century {c}\",\"value\":\"{t:.1} K\"}}"))
        .collect();
    format!(
        "{{\"metrics\":{{\"centuries\":{centuries},\"years\":{years},\"final_temp\":{:.1},\"final_pressure\":{:.1},\"warming\":{:.1},\"gap_left\":{:.1}}},\"verdict\":\"{}\",\"rows\":[{}]}}",
        r.final_temp, r.final_pressure, r.warming, r.gap_left, r.verdict, rows.join(","))
}

fn print_result(r: &SimResult, inp: &Input, is_demo: bool) {
    if is_demo {
        println!("ARA 1431 — Terraforming Sandbox (demo, 2026-12-18)");
    } else {
        println!("ARA 1431 — Terraforming Sandbox");
    }
    println!("{:.0} K -> {:.0} K target · {:.0} kPa start · warming {:.1} K/century",
             inp.start_temp_k, inp.target_temp_k, inp.pressure_kpa, r.warming);
    for (c, t) in &r.series {
        if c % 10 == 0 { println!("- century {c:<4} {t:.1} K"); }
    }
    if r.centuries >= 0 {
        println!("target reached in {} centuries ({} years) · final {:.1} K · {:.1} kPa",
                 r.centuries, r.centuries * 100, r.final_temp, r.final_pressure);
    } else {
        println!("target not reached in horizon · final {:.1} K · {:.1} kPa · gap {:.1} K",
                 r.final_temp, r.final_pressure, r.gap_left);
    }
    println!("verdict: {}", r.verdict.trim_start_matches("v_"));
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:14310");
    println!("ARA 1431 at http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(2)));
            let mut raw: Vec<u8> = Vec::new();
            let mut buf = [0u8; 8192];
            loop {
                match s.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        raw.extend_from_slice(&buf[..n]);
                        let text = String::from_utf8_lossy(&raw);
                        if let Some(pos) = text.find("\r\n\r\n") {
                            let want: usize = text[..pos].lines()
                                .find_map(|l| l.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .and_then(|v| v.trim().parse().ok()))
                                .unwrap_or(0);
                            if raw.len() >= pos + 4 + want { break; }
                        }
                        if raw.len() > 65536 { break; }
                    }
                    Err(_) => break,
                }
            }
            let req = String::from_utf8_lossy(&raw).to_string();
            let mut parts = req.splitn(2, "\r\n\r\n");
            let head = parts.next().unwrap_or("");
            let body = parts.next().unwrap_or("");
            let line = head.lines().next().unwrap_or("");
            let (code, ctype, payload) = if line.starts_with("GET / ") || line == "GET / HTTP/1.1" {
                (200, "text/html; charset=utf-8", PAGE.to_string())
            } else if line.starts_with("GET /api/health") {
                (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1431\",\"porta\":{PORT}}}"))
            } else if line.starts_with("GET /api/demo") {
                (200, "application/json", result_json(&demo()))
            } else if line.starts_with("POST /api/simulate") {
                match input_from_json(body).and_then(|i| simulate(&i)) {
                    Ok(r) => (200, "application/json", result_json(&r)),
                    Err(e) => (400, "application/json", format!("{{\"error\":\"{e}\"}}")),
                }
            } else {
                (404, "application/json", "{\"error\":\"not found\"}".to_string())
            };
            let resp = format!("HTTP/1.1 {code} OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                               payload.len(), payload);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    let code = match cmd {
        "--version" => { println!("ara1431 1.0.0"); 0 }
        "demo" => { print_result(&demo(), &DEMO, true); 0 }
        "simulate" => {
            match args.get(1).map(|p| std::fs::read_to_string(p)) {
                Some(Ok(text)) => match input_from_json(&text) {
                    Ok(inp) => match simulate(&inp) {
                        Ok(r) => { print_result(&r, &inp, false); 0 }
                        Err(e) => { eprintln!("error: {e}"); 1 }
                    },
                    Err(e) => { eprintln!("error: {e}"); 1 }
                },
                _ => { eprintln!("error: cannot read scenario file"); 1 }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(out, grafico_svg()) {
                Ok(()) => { println!("wrote {out}"); 0 }
                Err(e) => { eprintln!("error: {e}"); 1 }
            }
        }
        "serve" => { serve(); 0 }
        "" | "-h" | "--help" => {
            println!("usage: ara1431 demo | simulate <file.json> | grafico [out.svg] | serve | --version");
            0
        }
        _ => { eprintln!("unknown command: {cmd}"); 2 }
    };
    std::process::exit(code);
}
