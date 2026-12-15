//! Núcleo do ARA 607: manifesto com SHA-256, cópia datada, verificação,
//! retenção (quantos potes guardar) e próxima execução programada.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::sha256::sha256_hex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    pub caminho: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Verificacao {
    pub integros: Vec<String>,
    pub alterados: Vec<String>,
    pub faltando: Vec<String>,
    pub extras: Vec<String>,
}

impl Verificacao {
    pub fn ok(&self) -> bool {
        self.alterados.is_empty() && self.faltando.is_empty() && self.extras.is_empty()
    }
}

fn coletar(base: &Path, atual: &Path, saida: &mut Vec<Entrada>) -> io::Result<()> {
    let mut itens: Vec<PathBuf> = fs::read_dir(atual)?.map(|e| e.map(|e| e.path())).collect::<Result<_, _>>()?;
    itens.sort();
    for caminho in itens {
        if caminho.is_dir() {
            coletar(base, &caminho, saida)?;
        } else if caminho.is_file() {
            let dados = fs::read(&caminho)?;
            let rel = caminho.strip_prefix(base).unwrap_or(&caminho);
            saida.push(Entrada {
                caminho: rel.to_string_lossy().replace('\\', "/"),
                bytes: dados.len() as u64,
                sha256: sha256_hex(&dados),
            });
        }
    }
    Ok(())
}

pub fn manifesto_de_pasta(pasta: &Path) -> io::Result<Vec<Entrada>> {
    let mut entradas = Vec::new();
    coletar(pasta, pasta, &mut entradas)?;
    entradas.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    Ok(entradas)
}

pub fn manifesto_texto(entradas: &[Entrada]) -> String {
    let mut texto = String::from("# manifesto ara607 v1 — caminho<TAB>bytes<TAB>sha256\n");
    for e in entradas {
        texto.push_str(&format!("{}\t{}\t{}\n", e.caminho, e.bytes, e.sha256));
    }
    texto
}

pub fn parse_manifesto(texto: &str) -> Result<Vec<Entrada>, String> {
    let mut entradas = Vec::new();
    for (n, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let partes: Vec<&str> = linha.split('\t').collect();
        if partes.len() != 3 {
            return Err(format!("linha {} do manifesto inválida", n + 1));
        }
        entradas.push(Entrada {
            caminho: partes[0].to_string(),
            bytes: partes[1].parse().map_err(|_| format!("bytes inválidos na linha {}", n + 1))?,
            sha256: partes[2].to_string(),
        });
    }
    Ok(entradas)
}

pub fn comparar(esperado: &[Entrada], encontrado: &[Entrada]) -> Verificacao {
    let esp: BTreeMap<&str, &Entrada> = esperado.iter().map(|e| (e.caminho.as_str(), e)).collect();
    let enc: BTreeMap<&str, &Entrada> = encontrado.iter().map(|e| (e.caminho.as_str(), e)).collect();
    let mut v = Verificacao::default();
    for (caminho, e) in &esp {
        match enc.get(caminho) {
            None => v.faltando.push(caminho.to_string()),
            Some(f) if f.sha256 == e.sha256 && f.bytes == e.bytes => v.integros.push(caminho.to_string()),
            Some(_) => v.alterados.push(caminho.to_string()),
        }
    }
    for caminho in enc.keys() {
        if !esp.contains_key(caminho) {
            v.extras.push(caminho.to_string());
        }
    }
    v
}

pub fn verificar_pasta(pasta: &Path, esperado: &[Entrada]) -> io::Result<Verificacao> {
    Ok(comparar(esperado, &manifesto_de_pasta(pasta)?))
}

/// Copia a origem para `destino/rotulo/` e grava o manifesto ao lado.
/// Só pastas locais indicadas pelo usuário — nenhum destino de rede.
pub fn copiar(origem: &Path, destino: &Path, rotulo: &str) -> io::Result<(Vec<Entrada>, PathBuf)> {
    let entradas = manifesto_de_pasta(origem)?;
    let pote = destino.join(rotulo);
    for e in &entradas {
        let alvo = pote.join(&e.caminho);
        if let Some(pai) = alvo.parent() {
            fs::create_dir_all(pai)?;
        }
        fs::copy(origem.join(&e.caminho), &alvo)?;
    }
    fs::create_dir_all(&pote)?;
    fs::write(pote.join("MANIFESTO-ara607.txt"), manifesto_texto(&entradas))?;
    Ok((entradas, pote))
}

/// Retenção: dados rótulos datados (ordenáveis), mantém os `manter` mais novos.
pub fn retencao(rotulos: &[String], manter: usize) -> (Vec<String>, Vec<String>) {
    let mut ordenados: Vec<String> = rotulos.to_vec();
    ordenados.sort();
    ordenados.dedup();
    let corte = ordenados.len().saturating_sub(manter);
    (ordenados[corte..].to_vec(), ordenados[..corte].to_vec())
}

fn dias_no_mes(ano: i64, mes: u32) -> u32 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0 => 29,
        2 => 28,
        _ => 30,
    }
}

/// Próxima execução diária: agora "AAAA-MM-DD HH:MM", hora "HH:MM".
pub fn proxima_execucao(agora: &str, hora: &str) -> Result<String, String> {
    let erro = || format!("data/hora inválida: '{agora}' / '{hora}' (use AAAA-MM-DD HH:MM e HH:MM)");
    let (data, relogio) = agora.split_once(' ').ok_or_else(erro)?;
    let d: Vec<&str> = data.split('-').collect();
    let r: Vec<&str> = relogio.split(':').collect();
    let h: Vec<&str> = hora.split(':').collect();
    if d.len() != 3 || r.len() != 2 || h.len() != 2 {
        return Err(erro());
    }
    let (mut ano, mut mes, mut dia): (i64, u32, u32) = (
        d[0].parse().map_err(|_| erro())?,
        d[1].parse().map_err(|_| erro())?,
        d[2].parse().map_err(|_| erro())?,
    );
    let agora_min: u32 = r[0].parse::<u32>().map_err(|_| erro())? * 60 + r[1].parse::<u32>().map_err(|_| erro())?;
    let (hh, mm): (u32, u32) = (h[0].parse().map_err(|_| erro())?, h[1].parse().map_err(|_| erro())?);
    if !(1..=12).contains(&mes) || dia < 1 || dia > dias_no_mes(ano, mes) || hh > 23 || mm > 59 {
        return Err(erro());
    }
    if hh * 60 + mm <= agora_min {
        dia += 1;
        if dia > dias_no_mes(ano, mes) {
            dia = 1;
            mes += 1;
            if mes > 12 {
                mes = 1;
                ano += 1;
            }
        }
    }
    Ok(format!("{ano:04}-{mes:02}-{dia:02} {hh:02}:{mm:02}"))
}

pub fn formatar_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.0).replace('.', ",")
    } else {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0)).replace('.', ",")
    }
}

pub fn mascarar_segredo(segredo: &str) -> String {
    let chars: Vec<char> = segredo.chars().collect();
    if chars.len() >= 8 {
        format!("••••{}", chars[chars.len() - 4..].iter().collect::<String>())
    } else {
        "••••".to_string()
    }
}

/// Mascara credenciais em destinos/URLs exibidos (token=, senha=, user:pass@).
pub fn mascarar_destino(destino: &str) -> String {
    let mut saida = destino.to_string();
    for chave in ["token=", "senha=", "password=", "secret=", "api_key="] {
        while let Some(pos) = saida.to_lowercase().find(chave) {
            let inicio = pos + chave.len();
            let fim = saida[inicio..]
                .find(|c| c == '&' || c == ' ' || c == '/')
                .map(|i| inicio + i)
                .unwrap_or(saida.len());
            let mascarado = mascarar_segredo(&saida[inicio..fim]);
            saida.replace_range(inicio..fim, &mascarado);
            break;
        }
    }
    saida
}

pub struct Demo {
    pub entradas: Vec<Entrada>,
    pub total_bytes: u64,
    pub duplicados: usize,
    pub verificacao: Verificacao,
    pub manter: Vec<String>,
    pub remover: Vec<String>,
    pub proxima: String,
}

/// Demo determinística e offline sobre `exemplo/origem/` (simulação local).
pub fn demo() -> io::Result<Demo> {
    let origem = Path::new(env!("CARGO_MANIFEST_DIR")).join("exemplo").join("origem");
    let entradas = manifesto_de_pasta(&origem)?;
    let total_bytes: u64 = entradas.iter().map(|e| e.bytes).sum();
    let hashes: BTreeSet<&str> = entradas.iter().map(|e| e.sha256.as_str()).collect();
    // Simulação local rotulada: um pote conferido contra si mesmo.
    let verificacao = comparar(&entradas, &entradas);
    let rotulos: Vec<String> = (8..=14).map(|d| format!("2026-12-{d:02}")).collect();
    let (manter, remover) = retencao(&rotulos, 3);
    Ok(Demo {
        duplicados: entradas.len() - hashes.len(),
        entradas,
        total_bytes,
        verificacao,
        manter,
        remover,
        proxima: proxima_execucao("2026-12-15 03:45", "02:30").unwrap(),
    })
}
