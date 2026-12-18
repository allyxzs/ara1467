use std::io::{Read, Write};
use std::net::TcpListener;
use ara1467::nucleo::{demo, plan_from_json, plan_json};
use ara1467::grafico::grafico_svg;
use ara1467::web::PAGE;
const PORT: u16 = 14670;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|x| !x.starts_with("--lang")).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") => println!("ara1467 {}", env!("CARGO_PKG_VERSION")),
        Some("demo") => println!("{}", plan_json(&demo())),
        Some("plan") => {
            let Some(path) = args.get(1) else { eprintln!("plan needs a JSON file"); std::process::exit(2) };
            let src = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) });
            match plan_from_json(&src) { Ok(p) => println!("{}", plan_json(&p)),
                Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
        }
        Some("grafico") => {
            let out = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            if let Some(dir) = std::path::Path::new(&out).parent() { let _ = std::fs::create_dir_all(dir); }
            std::fs::write(&out, grafico_svg()).expect("write grafico"); println!("{out}");
        }
        Some("serve") => serve(),
        _ => println!("usage: ara1467 demo|plan <family.json>|grafico [path]|serve|--version"),
    }
}
fn respond(stream: &mut std::net::TcpStream, code: u32, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind");
    println!("ARA 1467 on http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        let Ok(mut s) = stream else { continue };
        let mut buf = [0u8; 16384]; let n = s.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.split_whitespace();
        let method = parts.next().unwrap_or(""); let path = parts.next().unwrap_or("");
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
        match (method, path) {
            ("GET", "/") => respond(&mut s, 200, "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => respond(&mut s, 200, "application/json", "{\"ok\":true,\"agente\":\"ara1467\",\"porta\":14670}"),
            ("GET", "/api/demo") => respond(&mut s, 200, "application/json", &plan_json(&demo())),
            ("POST", "/api/plan") => match plan_from_json(body) {
                Ok(p) => respond(&mut s, 200, "application/json", &plan_json(&p)),
                Err(e) => respond(&mut s, 400, "application/json", &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            },
            _ => respond(&mut s, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
}
