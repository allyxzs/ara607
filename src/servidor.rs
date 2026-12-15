//! Servidor local do ARA 607 — só 127.0.0.1:6070, sem rede externa.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::nucleo::proxima_execucao;
use crate::web::{demo_json, escapar_json, pagina};
use crate::{PORTA, VERSAO};

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn campo_json(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{campo}\"");
    let pos = corpo.find(&chave)? + chave.len();
    let resto = corpo[pos..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let fim = resto.find('"')?;
    Some(resto[..fim].to_string())
}

fn atender(mut stream: TcpStream) {
    let mut buf = [0u8; 16384];
    let lidos = stream.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("");
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
    match (metodo, rota) {
        ("GET", "/") | ("GET", "/index.html") => {
            responder(&mut stream, "200 OK", "text/html", &pagina())
        }
        ("GET", "/api/health") => responder(
            &mut stream,
            "200 OK",
            "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara607\",\"versao\":\"{VERSAO}\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => responder(&mut stream, "200 OK", "application/json", &demo_json()),
        ("POST", "/api/proxima") => {
            let agora = campo_json(corpo, "agora").unwrap_or_default();
            let hora = campo_json(corpo, "hora").unwrap_or_default();
            match proxima_execucao(&agora, &hora) {
                Ok(proxima) => responder(
                    &mut stream, "200 OK", "application/json",
                    &format!("{{\"proxima\":\"{proxima}\"}}"),
                ),
                Err(e) => responder(
                    &mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"erro\":\"{}\"}}", escapar_json(&e)),
                ),
            }
        }
        _ => responder(&mut stream, "404 Not Found", "application/json", "{\"erro\":\"rota não encontrada\"}"),
    }
}

pub fn servir(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || atender(stream));
        }
    }
}

pub fn serve(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 607 Backup Automático em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    servir(listener);
    Ok(())
}
