use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};

use ara607::grafico::grafico_svg;
use ara607::nucleo::{
    comparar, copiar, demo, formatar_bytes, manifesto_de_pasta, manifesto_texto,
    mascarar_destino, mascarar_segredo, parse_manifesto, proxima_execucao, retencao,
    verificar_pasta, Entrada,
};
use ara607::servidor::servir;
use ara607::sha256::sha256_hex;
use ara607::web::{demo_json, pagina};

fn pasta_temp(nome: &str) -> PathBuf {
    let pasta = std::env::temp_dir().join(format!("ara607-teste-{}-{nome}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    pasta
}

#[test]
fn sha256_vetores_conhecidos() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn demo_valores_conferidos() {
    let d = demo().unwrap();
    assert_eq!(d.entradas.len(), 5);
    assert_eq!(d.total_bytes, 566);
    assert_eq!(d.duplicados, 1);
    assert!(d.verificacao.ok());
    assert_eq!(d.verificacao.integros.len(), 5);
    assert_eq!(d.manter, vec!["2026-12-12", "2026-12-13", "2026-12-14"]);
    assert_eq!(d.remover.len(), 4);
    assert_eq!(d.proxima, "2026-12-16 02:30");
}

#[test]
fn manifesto_ida_e_volta() {
    let origem = Path::new(env!("CARGO_MANIFEST_DIR")).join("exemplo/origem");
    let entradas = manifesto_de_pasta(&origem).unwrap();
    let texto = manifesto_texto(&entradas);
    assert_eq!(parse_manifesto(&texto).unwrap(), entradas);
    assert!(parse_manifesto("linha quebrada").is_err());
}

#[test]
fn comparar_detecta_alterado_faltando_extra() {
    let a = vec![
        Entrada { caminho: "a.txt".into(), bytes: 3, sha256: "x".into() },
        Entrada { caminho: "b.txt".into(), bytes: 3, sha256: "y".into() },
    ];
    let b = vec![
        Entrada { caminho: "a.txt".into(), bytes: 4, sha256: "z".into() },
        Entrada { caminho: "c.txt".into(), bytes: 1, sha256: "w".into() },
    ];
    let v = comparar(&a, &b);
    assert_eq!(v.alterados, vec!["a.txt"]);
    assert_eq!(v.faltando, vec!["b.txt"]);
    assert_eq!(v.extras, vec!["c.txt"]);
    assert!(!v.ok());
}

#[test]
fn copiar_e_verificar_pote() {
    let origem = Path::new(env!("CARGO_MANIFEST_DIR")).join("exemplo/origem");
    let destino = pasta_temp("copia");
    let (entradas, pote) = copiar(&origem, &destino, "2026-12-15").unwrap();
    assert_eq!(entradas.len(), 5);
    assert!(pote.join("MANIFESTO-ara607.txt").exists());
    // O manifesto gravado dentro do pote é um arquivo extra na conferência
    // da pasta do pote; conferimos os arquivos copiados um a um.
    let v = verificar_pasta(&pote, &entradas).unwrap();
    assert_eq!(v.integros.len(), 5);
    assert_eq!(v.extras, vec!["MANIFESTO-ara607.txt"]);
    std::fs::write(pote.join("planilha.csv"), "adulterado").unwrap();
    let v2 = verificar_pasta(&pote, &entradas).unwrap();
    assert_eq!(v2.alterados, vec!["planilha.csv"]);
    let _ = std::fs::remove_dir_all(&destino);
}

#[test]
fn retencao_mantem_mais_novos() {
    let rotulos: Vec<String> = (1..=7).map(|d| format!("2026-12-{d:02}")).collect();
    let (ficam, saem) = retencao(&rotulos, 3);
    assert_eq!(ficam.len(), 3);
    assert_eq!(saem.len(), 4);
    assert_eq!(ficam[2], "2026-12-07");
}

#[test]
fn proxima_execucao_casos() {
    assert_eq!(proxima_execucao("2026-12-15 01:00", "02:30").unwrap(), "2026-12-15 02:30");
    assert_eq!(proxima_execucao("2026-12-15 03:45", "02:30").unwrap(), "2026-12-16 02:30");
    assert_eq!(proxima_execucao("2026-12-31 23:00", "02:30").unwrap(), "2027-01-01 02:30");
    assert_eq!(proxima_execucao("2028-02-28 23:00", "02:30").unwrap(), "2028-02-29 02:30");
    assert!(proxima_execucao("15/12/2026", "02:30").is_err());
}

#[test]
fn formatar_e_mascarar() {
    assert_eq!(formatar_bytes(566), "566 B");
    assert_eq!(formatar_bytes(2048), "2,0 KiB");
    assert_eq!(mascarar_segredo("abc12345"), "••••2345");
    let destino = mascarar_destino("/mnt/backup?token=abcdef1234&x=1");
    assert!(!destino.contains("abcdef"));
    assert!(destino.contains("••••1234"));
}

#[test]
fn grafico_e_pagina_deterministicos() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("documentos/contrato.txt"));
    assert!(pagina().contains("despensa de conservas"));
    assert!(demo_json().contains("\"total_bytes\":566"));
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    stream.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_e_proxima() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || servir(listener));

    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK") && health.contains("\"ara607\""));

    let demo_resp = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo_resp.contains("\"arquivos\":5"));

    let corpo = "{\"agora\":\"2026-12-15 03:45\",\"hora\":\"02:30\"}";
    let proxima = pedir(
        porta,
        &format!("POST /api/proxima HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{corpo}", corpo.len()),
    );
    assert!(proxima.contains("2026-12-16 02:30"));

    let pagina_resp = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina_resp.contains("Backup Automático"));
}
