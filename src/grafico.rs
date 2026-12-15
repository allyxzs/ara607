//! Gráfico SVG determinístico: tamanho de cada pote/arquivo da demo.
use crate::nucleo::{demo, formatar_bytes};

fn escapar(texto: &str) -> String {
    texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let d = demo().expect("demo offline");
    let largura = 820;
    let altura = 110 + 52 * d.entradas.len();
    let maximo = d.entradas.iter().map(|e| e.bytes).max().unwrap_or(1).max(1);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" \
         viewBox=\"0 0 {largura} {altura}\" font-family=\"Georgia,serif\">\n\
         <rect width=\"{largura}\" height=\"{altura}\" fill=\"#f7efe0\"/>\n\
         <text x=\"30\" y=\"42\" font-size=\"24\" fill=\"#4a3520\">ARA 607 — Potes na despensa (demo)</text>\n\
         <text x=\"30\" y=\"66\" font-size=\"13\" fill=\"#7a5c38\">{} arquivos · {} no total · {} duplicado(s) pelo SHA-256</text>\n",
        d.entradas.len(),
        formatar_bytes(d.total_bytes),
        d.duplicados
    );
    let mut y = 88;
    for e in &d.entradas {
        let w = (e.bytes as f64 / maximo as f64 * 430.0).round() as u64;
        s.push_str(&format!(
            "<text x=\"30\" y=\"{}\" font-size=\"14\" fill=\"#4a3520\">{}</text>\n\
             <rect x=\"30\" y=\"{}\" width=\"{w}\" height=\"16\" rx=\"8\" fill=\"#b5542d\"/>\n\
             <text x=\"{}\" y=\"{}\" font-size=\"12\" fill=\"#7a5c38\">{} · sha256 {}…</text>\n",
            y + 14,
            escapar(&e.caminho),
            y + 20,
            38 + w,
            y + 33,
            formatar_bytes(e.bytes),
            &e.sha256[..8]
        ));
        y += 52;
    }
    s.push_str("</svg>\n");
    s
}
