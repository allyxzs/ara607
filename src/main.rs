//! CLI do ARA 607 — demo/grafico/serve/manifesto/copiar/verificar/retencao/proxima.
use std::path::Path;
use std::process::ExitCode;

use ara607::grafico::grafico_svg;
use ara607::nucleo::{
    copiar, demo, formatar_bytes, manifesto_de_pasta, manifesto_texto, mascarar_destino,
    parse_manifesto, proxima_execucao, retencao, verificar_pasta,
};
use ara607::servidor::serve;
use ara607::{PORTA, VERSAO};

const AJUDA: &str = "\
ARA 607 — Backup Automático (local e privado)

Uso: ara607 <comando>
  demo                                  demonstração offline (exemplo/origem)
  grafico [arquivo]                     gera o gráfico SVG dos potes
  serve [--porta N]                     interface web em 127.0.0.1:6070
  manifesto <pasta>                     manifesto SHA-256 da pasta
  copiar <origem> <destino> <rótulo>    copia para destino/rótulo + manifesto
  verificar <pasta> <manifesto>         confere a pasta contra o manifesto
  retencao <manter> <rótulo...>         quais potes ficam e quais saem
  proxima <AAAA-MM-DD HH:MM> <HH:MM>    próxima execução diária
  --version | --help";

fn imprimir_demo() -> Result<(), Box<dyn std::error::Error>> {
    let d = demo()?;
    println!("ARA 607 — Backup Automático (demo offline, simulação local)");
    println!("Origem: exemplo/origem/ · {} arquivos · {} no total · {} duplicado(s) pelo SHA-256",
             d.entradas.len(), formatar_bytes(d.total_bytes), d.duplicados);
    for e in &d.entradas {
        println!("- {} · {} · sha256 {}…", e.caminho, formatar_bytes(e.bytes), &e.sha256[..12]);
    }
    println!("Verificação do pote: {} ({} íntegros)",
             if d.verificacao.ok() { "selo ✓ íntegro" } else { "PROBLEMA" },
             d.verificacao.integros.len());
    println!("Retenção (manter 3 de 2026-12-08…14): ficam {}; saem {}",
             d.manter.join(", "), d.remover.join(", "));
    println!("Próxima execução (diária às 02:30, agora 2026-12-15 03:45): {}", d.proxima);
    Ok(())
}

fn executar(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    match args.first().map(String::as_str) {
        None | Some("demo") => imprimir_demo(),
        Some("--version") | Some("-V") => {
            println!("ara607 {VERSAO}");
            Ok(())
        }
        Some("--help") | Some("-h") => {
            println!("{AJUDA}");
            Ok(())
        }
        Some("grafico") => {
            let arquivo = args.get(1).map(String::as_str).unwrap_or("assets/grafico.svg");
            if let Some(pai) = Path::new(arquivo).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai)?;
                }
            }
            std::fs::write(arquivo, grafico_svg())?;
            println!("Gráfico gravado em {arquivo}");
            Ok(())
        }
        Some("serve") => {
            let porta = args
                .windows(2)
                .find(|j| j[0] == "--porta")
                .and_then(|j| j[1].parse().ok())
                .unwrap_or(PORTA);
            serve(porta)?;
            Ok(())
        }
        Some("manifesto") => {
            let pasta = args.get(1).ok_or("uso: ara607 manifesto <pasta>")?;
            print!("{}", manifesto_texto(&manifesto_de_pasta(Path::new(pasta))?));
            Ok(())
        }
        Some("copiar") => {
            let (origem, destino, rotulo) = (
                args.get(1).ok_or("uso: ara607 copiar <origem> <destino> <rótulo>")?,
                args.get(2).ok_or("uso: ara607 copiar <origem> <destino> <rótulo>")?,
                args.get(3).ok_or("uso: ara607 copiar <origem> <destino> <rótulo>")?,
            );
            let (entradas, pote) = copiar(Path::new(origem), Path::new(destino), rotulo)?;
            let total: u64 = entradas.iter().map(|e| e.bytes).sum();
            println!("Pote {} lacrado: {} arquivos, {} (destino {})",
                     rotulo, entradas.len(), formatar_bytes(total),
                     mascarar_destino(&pote.display().to_string()));
            Ok(())
        }
        Some("verificar") => {
            let pasta = args.get(1).ok_or("uso: ara607 verificar <pasta> <manifesto>")?;
            let manifesto = args.get(2).ok_or("uso: ara607 verificar <pasta> <manifesto>")?;
            let esperado = parse_manifesto(&std::fs::read_to_string(manifesto)?)?;
            let v = verificar_pasta(Path::new(pasta), &esperado)?;
            println!("Íntegros: {} · alterados: {} · faltando: {} · extras: {}",
                     v.integros.len(), v.alterados.len(), v.faltando.len(), v.extras.len());
            for (rotulo, lista) in [("alterado", &v.alterados), ("faltando", &v.faltando), ("extra", &v.extras)] {
                for item in lista {
                    println!("- {rotulo}: {item}");
                }
            }
            if v.ok() {
                println!("Selo ✓ pote íntegro.");
                Ok(())
            } else {
                Err("verificação falhou".into())
            }
        }
        Some("retencao") => {
            let manter: usize = args.get(1).ok_or("uso: ara607 retencao <manter> <rótulo...>")?.parse()?;
            let (ficam, saem) = retencao(&args[2..], manter);
            println!("Ficam: {}\nSaem: {}", ficam.join(", "), saem.join(", "));
            Ok(())
        }
        Some("proxima") => {
            let agora = args.get(1).ok_or("uso: ara607 proxima <AAAA-MM-DD HH:MM> <HH:MM>")?;
            let hora = args.get(2).ok_or("uso: ara607 proxima <AAAA-MM-DD HH:MM> <HH:MM>")?;
            println!("{}", proxima_execucao(agora, hora)?);
            Ok(())
        }
        Some(outro) => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}").into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
