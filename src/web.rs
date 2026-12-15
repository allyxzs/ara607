//! Interface-objeto do ARA 607: despensa de conservas com potes datados
//! e selo de verificação.
use crate::nucleo::{demo, formatar_bytes};

pub fn escapar_json(texto: &str) -> String {
    let mut s = String::new();
    for c in texto.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s
}

pub fn demo_json() -> String {
    let d = demo().expect("demo offline");
    let itens: Vec<String> = d
        .entradas
        .iter()
        .map(|e| {
            format!(
                "{{\"caminho\":\"{}\",\"bytes\":{},\"sha256\":\"{}\"}}",
                escapar_json(&e.caminho), e.bytes, e.sha256
            )
        })
        .collect();
    format!(
        "{{\"arquivos\":{},\"total_bytes\":{},\"duplicados\":{},\"verificado\":{},\
         \"proxima\":\"{}\",\"manter\":[{}],\"remover\":[{}],\"entradas\":[{}]}}",
        d.entradas.len(),
        d.total_bytes,
        d.duplicados,
        d.verificacao.ok(),
        d.proxima,
        d.manter.iter().map(|r| format!("\"{r}\"")).collect::<Vec<_>>().join(","),
        d.remover.iter().map(|r| format!("\"{r}\"")).collect::<Vec<_>>().join(","),
        itens.join(",")
    )
}

pub fn pagina() -> String {
    let d = demo().expect("demo offline");
    let mut potes = String::new();
    for (i, e) in d.entradas.iter().enumerate() {
        let cor = ["#b5542d", "#7d8c3f", "#c98a2d", "#8c4a6b", "#3f6d8c"][i % 5];
        potes.push_str(&format!(
            "<div class=\"pote\"><div class=\"tampa\"></div><div class=\"vidro\" style=\"background:linear-gradient({cor}cc,{cor})\">
             <div class=\"rotulo\"><strong>{}</strong><span>{}</span><span class=\"hash\">sha256 {}…</span></div>
             <div class=\"selo\">✓ verificado</div></div></div>",
            e.caminho,
            formatar_bytes(e.bytes),
            &e.sha256[..8]
        ));
    }
    format!(
        r##"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 607 — Backup Automático</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;font-family:Georgia,'Times New Roman',serif;
background:linear-gradient(#efe3cb,#e0cda6);color:#4a3520;min-height:100vh}}
.despensa{{max-width:980px;margin:0 auto;padding:26px 18px 50px}}
.placa{{text-align:center;background:#4a3520;color:#f7efe0;border:4px double #c9a45c;padding:14px}}
.placa h1{{margin:0;font-size:30px;font-variant:small-caps;letter-spacing:.1em}}
.placa p{{margin:4px 0 0;font-style:italic;color:#e8d3a8}}
.armario{{background:linear-gradient(#8a6238,#75522e);padding:26px 22px 8px;border:10px solid #5d3f22;
box-shadow:inset 0 0 50px rgba(0,0,0,.35)}}
.prateleira{{display:flex;gap:20px;flex-wrap:wrap;justify-content:center;
border-bottom:14px solid #5d3f22;padding-bottom:0;margin-bottom:22px}}
.pote{{width:150px;text-align:center}}
.tampa{{height:16px;background:repeating-linear-gradient(90deg,#b8b0a0 0 6px,#8f887a 6px 12px);
border-radius:4px 4px 0 0;margin:0 18px}}
.vidro{{height:172px;border-radius:10px 10px 16px 16px;border:3px solid rgba(255,255,255,.55);
position:relative;padding-top:34px;box-shadow:inset -14px 0 24px rgba(0,0,0,.25),inset 10px 0 18px rgba(255,255,255,.25)}}
.rotulo{{background:#fdf8ec;margin:0 12px;padding:8px 6px;border:1px dashed #b5542d;font-size:12px}}
.rotulo strong{{display:block;font-size:13px;word-break:break-all}}
.rotulo span{{display:block;color:#7a5c38}}
.hash{{font-family:ui-monospace,monospace;font-size:11px}}
.selo{{position:absolute;bottom:12px;left:50%;transform:translateX(-50%) rotate(-6deg);
background:#fdf8ec;color:#5c7a2e;border:2px solid #5c7a2e;border-radius:50%;
width:74px;height:44px;display:flex;align-items:center;justify-content:center;
font-size:11px;font-weight:bold;text-align:center}}
.caderno{{background:#fdf8ec;border:1px solid #c9a45c;padding:20px 22px;margin-top:18px;
background-image:repeating-linear-gradient(transparent 0 27px,#e5d9bd 27px 28px)}}
.caderno h2{{margin:0 0 8px;font-variant:small-caps}}
.caderno input{{font-family:inherit;padding:6px;border:1px solid #c9a45c;background:#fff}}
button{{background:#b5542d;border:2px solid #7d3a1d;color:#fdf8ec;font-family:inherit;
font-weight:bold;padding:8px 16px;cursor:pointer}}
#resultado{{margin-top:12px;font-style:italic}}
.rodape{{text-align:center;font-style:italic;color:#7a5c38;margin-top:16px;font-size:13px}}
</style></head><body><div class="despensa">
<div class="placa"><h1>ARA 607 · Backup Automático</h1>
<p>despensa de conservas — potes datados, selo de verificação</p></div>
<div class="armario"><div class="prateleira">{potes}</div></div>
<div class="caderno">
<h2>Caderno da despensa</h2>
<p>Demo (simulação local): <strong>{arquivos} arquivos</strong>, {total} no total,
{duplicados} duplicado(s) pelo SHA-256. Retenção de 3 potes sobre 2026-12-08…14:
ficam {manter}; saem {remover}.</p>
<p>Próxima conserva: agora <input id="agora" value="2026-12-15 03:45" size="16">
todo dia às <input id="hora" value="02:30" size="6">
<button id="calcular">Calcular</button></p>
<div id="resultado">Próxima execução da demo: {proxima}</div>
</div>
<p class="rodape">Local e privado · 127.0.0.1:6070 · cópias só para pastas que você indicar</p>
</div>
<script>
document.getElementById("calcular").onclick = async () => {{
  const r = await fetch("/api/proxima", {{method:"POST",
    headers:{{"Content-Type":"application/json"}},
    body: JSON.stringify({{agora: agora.value, hora: hora.value}})}});
  const d = await r.json();
  resultado.textContent = d.proxima
    ? "Próxima execução: " + d.proxima
    : "Confira a data/hora: " + (d.erro || "inválida");
}};
</script></body></html>"##,
        arquivos = d.entradas.len(),
        total = formatar_bytes(d.total_bytes),
        duplicados = d.duplicados,
        manter = d.manter.join(", "),
        remover = d.remover.join(", "),
        proxima = d.proxima,
    )
}
