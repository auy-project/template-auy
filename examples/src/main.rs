//! Ambiente de prova do `template-auy`: servidor HTTP mínimo em `std`, páginas SSR e parciais.
//!
//! `make show` sobe o servidor e abre o navegador; `make html` exporta o HTML final.

mod pages;
mod state;

use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::thread;

use pages::MultiPage;
use sha2::{Digest, Sha256 as Hasher};
use state::{AppState, Shared, lock};

const JS: &str = include_str!("../../assets/auy-mini.js");
const DEFAULT_PORT: u16 = 8080;

struct Request {
    method: String,
    path: String,
    query: String,
    body: String,
    if_none_match: Option<String>,
}

struct Response {
    status: u16,
    content_type: &'static str,
    body: String,
    headers: Vec<(&'static str, String)>,
}

impl Response {
    fn html(body: String) -> Self {
        Self {
            status: 200,
            content_type: "text/html; charset=utf-8",
            body,
            headers: Vec::new(),
        }
    }

    fn text(body: String) -> Self {
        Self {
            status: 200,
            content_type: "text/plain; charset=utf-8",
            body,
            headers: Vec::new(),
        }
    }

    fn redirect(location: &str) -> Self {
        Self {
            status: 303,
            content_type: "text/plain; charset=utf-8",
            body: String::from("ver outro recurso"),
            headers: vec![("Location", String::from(location))],
        }
    }

    fn not_found() -> Self {
        Self {
            status: 404,
            content_type: "text/html; charset=utf-8",
            body: pages::not_found(),
            headers: Vec::new(),
        }
    }

    fn unprocessable(body: String) -> Self {
        Self {
            status: 422,
            content_type: "text/html; charset=utf-8",
            body,
            headers: Vec::new(),
        }
    }
}

fn main() {
    let mut port = DEFAULT_PORT;
    let mut open = false;
    let mut export: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--open" => open = true,
            "--port" => {
                port = args
                    .next()
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(port);
            }
            "--export" => export = args.next(),
            _ => {}
        }
    }

    if let Some(directory) = export {
        export_html(&directory);
        return;
    }

    let shared: Shared = Arc::new(std::sync::Mutex::new(AppState::new()));
    let address = format!("127.0.0.1:{port}");
    let Ok(listener) = TcpListener::bind(&address) else {
        eprintln!("não foi possível escutar em {address}");
        return;
    };
    let url = format!("http://{address}/");
    println!("template-auy examples em {url}");
    println!("rotas: /spa /multi /dynamic /table /form /assets /integration /agent");
    println!("HTML final: /raw?path=/spa ou `make html`");
    if open {
        open_browser(&url);
    }
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            continue;
        };
        let shared = Arc::clone(&shared);
        thread::spawn(move || handle(stream, &shared));
    }
}

fn open_browser(url: &str) {
    let result = if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn()
    } else if cfg!(target_os = "windows") {
        Command::new("cmd").args(["/C", "start", url]).spawn()
    } else {
        Command::new("xdg-open").arg(url).spawn()
    };
    if result.is_err() {
        println!("abra manualmente {url}");
    }
}

fn export_html(directory: &str) {
    let state = AppState::new();
    if std::fs::create_dir_all(directory).is_err() {
        eprintln!("falha ao criar {directory}");
        return;
    }
    for (name, body) in pages::export_routes(&state) {
        let path = Path::new(directory).join(name);
        if let Err(error) = std::fs::write(&path, body) {
            eprintln!("falha ao escrever {}: {error}", path.display());
        } else {
            println!("{}", path.display());
        }
    }
}

fn handle(mut stream: TcpStream, shared: &Shared) {
    let Some(request) = read_request(&mut stream) else {
        return;
    };
    let head = request.method == "HEAD";
    let mut response = route(&request, shared);
    if response.status == 200 {
        let etag = etag(&response.body);
        response.headers.push(("ETag", etag.clone()));
        response
            .headers
            .push(("Cache-Control", String::from("no-cache")));
        if request.if_none_match.as_deref() == Some(etag.as_str()) {
            response.status = 304;
            response.body.clear();
        }
    }
    write_response(&mut stream, &response, head);
}

fn etag(body: &str) -> String {
    let digest = Hasher::digest(body.as_bytes());
    let mut out = String::from("\"");
    for byte in digest {
        write!(out, "{byte:02x}").unwrap_or(());
    }
    out.push('"');
    out
}

fn read_request(stream: &mut TcpStream) -> Option<Request> {
    let mut data: Vec<u8> = Vec::new();
    let mut buffer = [0_u8; 1024];
    let header_end = loop {
        let read = stream.read(&mut buffer).ok()?;
        if read == 0 {
            return None;
        }
        data.extend_from_slice(&buffer[..read]);
        if let Some(position) = find(&data, b"\r\n\r\n") {
            break position;
        }
    };
    let head = String::from_utf8_lossy(&data[..header_end]).into_owned();
    let mut lines = head.lines();
    let request_line = lines.next()?;
    let mut parts = request_line.split_whitespace();
    let method = String::from(parts.next()?);
    let target = parts.next()?;
    let (path, query) = target
        .split_once('?')
        .map_or((target, ""), |(path, query)| (path, query));
    let path = String::from(path);
    let query = String::from(query);
    let mut length = 0;
    let mut if_none_match = None;
    for line in lines {
        let lower = line.to_ascii_lowercase();
        if let Some(value) = lower.strip_prefix("content-length:") {
            length = value.trim().parse().unwrap_or(0);
        }
        if let Some(value) = lower.strip_prefix("if-none-match:") {
            if_none_match = Some(String::from(value.trim()));
        }
    }
    let body_start = header_end.saturating_add(4);
    let mut body = data.get(body_start..).unwrap_or_default().to_vec();
    while body.len() < length {
        let read = stream.read(&mut buffer).ok()?;
        if read == 0 {
            break;
        }
        body.extend_from_slice(&buffer[..read]);
    }
    Some(Request {
        method,
        path,
        query,
        body: String::from_utf8_lossy(&body).into_owned(),
        if_none_match,
    })
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn write_response(stream: &mut TcpStream, response: &Response, head_only: bool) {
    let reason = match response.status {
        200 => "OK",
        303 => "See Other",
        304 => "Not Modified",
        404 => "Not Found",
        422 => "Unprocessable Content",
        _ => "OK",
    };
    let mut head = format!(
        "HTTP/1.1 {} {reason}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n",
        response.status,
        response.content_type,
        response.body.len()
    );
    for (name, value) in &response.headers {
        write!(head, "{name}: {value}\r\n").unwrap_or(());
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    if !head_only {
        let _ = stream.write_all(response.body.as_bytes());
    }
}

fn javascript(source: &str) -> Response {
    Response {
        status: 200,
        content_type: "text/javascript; charset=utf-8",
        body: String::from(source),
        headers: Vec::new(),
    }
}

fn route(request: &Request, shared: &Shared) -> Response {
    let state = lock(shared);
    let method = if request.method == "HEAD" {
        "GET"
    } else {
        request.method.as_str()
    };
    match (method, request.path.as_str()) {
        ("GET", "/") => Response::html(pages::home()),
        ("GET", "/spa") => Response::html(pages::spa()),
        ("GET", "/multi") => Response::html(pages::multi(MultiPage::Home)),
        ("GET", "/multi/about") => Response::html(pages::multi(MultiPage::About)),
        ("GET", "/multi/contact") => Response::html(pages::multi(MultiPage::Contact)),
        ("GET", "/dynamic") => Response::html(pages::dynamic(&state)),
        ("GET", "/table") => {
            let filter = query_value(&request.query, "q").unwrap_or_default();
            Response::html(pages::table(&state, &filter))
        }
        ("GET", "/form") => Response::html(pages::form(None)),
        ("GET", "/assets") => Response::html(pages::assets()),
        ("GET", "/integration") => Response::html(pages::integration()),
        ("GET", "/agent") => Response::html(pages::agent()),
        ("GET", "/assets/auy-mini.js") => javascript(JS),
        ("GET", "/assets/spa.js") => javascript(pages::SPA_JS),
        ("GET", "/assets/app.css") => Response {
            status: 200,
            content_type: "text/css; charset=utf-8",
            body: String::from(pages::site_css()),
            headers: Vec::new(),
        },
        ("GET", "/raw") => {
            let target = query_value(&request.query, "path").unwrap_or_else(|| String::from("/"));
            Response::text(render_route(&target, &state))
        }
        ("POST", "/form") => {
            let name = form_value(&request.body, "name").unwrap_or_default();
            let qty = form_value(&request.body, "qty")
                .and_then(|value| value.parse().ok())
                .unwrap_or(1);
            match pages::validate_item(&name, qty) {
                Ok((name, qty)) => {
                    drop(state);
                    lock(shared).add(&name, qty);
                    Response::redirect("/table")
                }
                Err(message) => Response::unprocessable(pages::form(Some(message))),
            }
        }
        ("POST", "/dynamic/increment") => {
            drop(state);
            lock(shared).increment();
            Response::redirect("/dynamic")
        }
        ("POST", "/partial/counter") => {
            drop(state);
            let value = lock(shared).increment();
            Response::html(pages::counter_partial(value))
        }
        ("POST", "/partial/items") => {
            let mode = form_value(&request.body, "mode").unwrap_or_default();
            if mode == "filter" {
                let filter = form_value(&request.body, "q").unwrap_or_default();
                Response::html(pages::table_partial(&state, &filter))
            } else {
                let name = form_value(&request.body, "name").unwrap_or_default();
                drop(state);
                let mut guard = lock(shared);
                if !name.trim().is_empty() {
                    guard.add(name.trim(), 1);
                }
                Response::html(pages::table_partial(&guard, ""))
            }
        }
        ("POST", "/agent/confirm") => Response::redirect("/agent"),
        _ => Response::not_found(),
    }
}

fn render_route(path: &str, state: &AppState) -> String {
    match path {
        "/" => pages::home(),
        "/spa" => pages::spa(),
        "/multi" => pages::multi(MultiPage::Home),
        "/multi/about" => pages::multi(MultiPage::About),
        "/multi/contact" => pages::multi(MultiPage::Contact),
        "/dynamic" => pages::dynamic(state),
        "/table" => pages::table(state, ""),
        "/form" => pages::form(None),
        "/assets" => pages::assets(),
        "/integration" => pages::integration(),
        "/agent" => pages::agent(),
        _ => pages::not_found(),
    }
}

fn query_value(query: &str, key: &str) -> Option<String> {
    pair_value(query, key)
}

fn form_value(body: &str, key: &str) -> Option<String> {
    pair_value(body, key)
}

fn pair_value(input: &str, key: &str) -> Option<String> {
    input.split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        (percent_decode(name) == key).then(|| percent_decode(value))
    })
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while let Some(byte) = bytes.get(index) {
        match byte {
            b'+' => out.push(b' '),
            b'%' => {
                let hex = bytes.get(index.saturating_add(1)..index.saturating_add(3));
                if let Some([high, low]) = hex.and_then(|slice| <&[u8; 2]>::try_from(slice).ok()) {
                    if let (Some(high), Some(low)) = (hex_value(*high), hex_value(*low)) {
                        out.push(high.saturating_mul(16).saturating_add(low));
                        index = index.saturating_add(2);
                    } else {
                        out.push(*byte);
                    }
                } else {
                    out.push(*byte);
                }
            }
            _ => out.push(*byte),
        }
        index = index.saturating_add(1);
    }
    String::from_utf8_lossy(&out).into_owned()
}

const fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{etag, percent_decode};

    #[test]
    fn etag_is_stable_quoted_sha256() {
        let one = etag("mesmo corpo");
        assert_eq!(one, etag("mesmo corpo"));
        assert_ne!(one, etag("outro corpo"));
        assert!(one.starts_with('"') && one.ends_with('"'));
        assert_eq!(one.len(), 66);
    }

    #[test]
    fn form_values_decode() {
        assert_eq!(percent_decode("a+b%20c"), "a b c");
        assert_eq!(percent_decode("sem%2Fescape"), "sem/escape");
    }
}
