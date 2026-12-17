//! CLI + local-only server (127.0.0.1:13270): demo | audit <file> | grafico [out] | serve | --version
use ara1327::{audit, chart_svg, demo, parse, stringify, web::PAGINA, PORTA};
use std::io::{Read, Write};
use std::net::TcpListener;
fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args = Vec::new(); let mut skip = false;
    for x in raw { if skip { skip = false; continue; } if x == "--lang" { skip = true; continue; } args.push(x); }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1327 1.0.0"),
            "demo" => println!("{}", stringify(&demo())),
            "audit" => {
                let path = args.get(1).ok_or("usage: audit <file.json>")?;
                let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                println!("{}", stringify(&audit(&parse(&text)?)?));
            }
            "grafico" => {
                let svg = chart_svg();
                if let Some(path) = args.get(1) { std::fs::write(path, svg).map_err(|e| e.to_string())?; }
                else { print!("{svg}"); }
            }
            "serve" => serve()?,
            "help" | "--help" | "-h" => println!("ARA 1327 · Traditional Music Archive 1.0.0\nUsage: demo | audit exemplo/records.json | grafico [out.svg] | serve | --version"),
            other => return Err(format!("unknown command {other}")),
        }
        Ok(())
    })();
    if let Err(e) = result { eprintln!("error: {e}"); std::process::exit(1); }
}
fn serve() -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).map_err(|e| e.to_string())?;
    println!("ARA 1327 at http://127.0.0.1:{PORTA}/");
    for stream in listener.incoming() {
        if let Ok(mut stream) = stream { let _ = handle(&mut stream); }
    }
    Ok(())
}
fn handle(stream: &mut std::net::TcpStream) -> std::io::Result<()> {
    let mut buf = Vec::new(); let mut chunk = [0u8; 4096];
    let header_end;
    loop {
        let read = stream.read(&mut chunk)?; if read == 0 { return Ok(()); }
        buf.extend_from_slice(&chunk[..read]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") { header_end = pos + 4; break; }
        if buf.len() > 65536 { return Ok(()); }
    }
    let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let mut parts = head.split_whitespace();
    let method = parts.next().unwrap_or(""); let path = parts.next().unwrap_or("/");
    let length: usize = head.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if k.trim().eq_ignore_ascii_case("content-length") { v.trim().parse().ok() } else { None }
    }).unwrap_or(0);
    while buf.len() < header_end + length {
        let read = stream.read(&mut chunk)?; if read == 0 { break; }
        buf.extend_from_slice(&chunk[..read]);
    }
    let body = String::from_utf8_lossy(&buf[header_end..(header_end + length).min(buf.len())]).to_string();
    let (code, ctype, payload) = match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1327\",\"porta\":{PORTA}}}")),
        ("GET", "/api/demo") => (200, "application/json", stringify(&demo())),
        ("POST", "/api/audit") => match parse(&body).and_then(|v| audit(&v)) {
            Ok(v) => (200, "application/json", stringify(&v)),
            Err(e) => (400, "application/json", format!("{{\"error\":{:?}}}", e)),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    };
    let status = if code == 200 { "OK" } else if code == 400 { "Bad Request" } else { "Not Found" };
    write!(stream, "HTTP/1.1 {code} {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}", payload.len())
}
