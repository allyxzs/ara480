//! Gráfico SVG da sessão de demonstração, desenhado à mão pelo próprio
//! código: folha pautada, fita bicolor, barras de WPM/precisão e o mapa
//! de calor das teclas. Saída determinística (conferida byte a byte no CI).

use crate::exemplo::analise_demo;
use crate::nucleo::{fmt1, rotulo_tecla, Analise};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn cor_tecla(a: &Analise, tecla: char) -> &'static str {
    match a.teclas.iter().find(|t| t.tecla == tecla) {
        None => "#efe6d0",
        Some(t) if t.erros == 0 => "#b9c69a",
        Some(t) if t.taxa_erro() < 34.0 => "#e8c877",
        Some(t) if t.taxa_erro() < 67.0 => "#dd8a4e",
        Some(_) => "#c0392b",
    }
}

pub fn grafico_svg() -> String {
    grafico_de(&analise_demo())
}

pub fn grafico_de(a: &Analise) -> String {
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n");
    // mesa e folha pautada
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#6e4f30\"/>\n");
    s.push_str("<rect x=\"26\" y=\"22\" width=\"768\" height=\"416\" fill=\"#f7f1de\" stroke=\"#c9b98f\" stroke-width=\"2\"/>\n");
    for i in 0..13 {
        let y = 118 + i * 26;
        s.push_str(&format!(
            "<line x1=\"46\" y1=\"{y}\" x2=\"774\" y2=\"{y}\" stroke=\"#b9c8d4\" stroke-width=\"1\"/>\n"
        ));
    }
    s.push_str("<line x1=\"86\" y1=\"22\" x2=\"86\" y2=\"438\" stroke=\"#d98a80\" stroke-width=\"2\"/>\n");
    // fita bicolor no topo da folha
    s.push_str("<rect x=\"26\" y=\"22\" width=\"768\" height=\"13\" fill=\"#26221e\"/>\n");
    s.push_str("<rect x=\"26\" y=\"35\" width=\"768\" height=\"13\" fill=\"#a93226\"/>\n");
    // título datilografado
    s.push_str("<text x=\"104\" y=\"82\" font-family=\"'Courier New',monospace\" font-size=\"30\" font-weight=\"bold\" fill=\"#2b2620\">ARA 480 · Teclado</text>\n");
    s.push_str("<text x=\"104\" y=\"106\" font-family=\"'Courier New',monospace\" font-size=\"15\" fill=\"#6b5f4c\">sessão de demonstração — texto 1, 38 s, acentos esquecidos</text>\n");
    // carimbo da nota
    s.push_str("<g transform=\"rotate(-7 700 82)\">\n");
    s.push_str("<rect x=\"636\" y=\"56\" width=\"128\" height=\"52\" fill=\"none\" stroke=\"#a93226\" stroke-width=\"3\"/>\n");
    s.push_str(&format!(
        "<text x=\"700\" y=\"90\" text-anchor=\"middle\" font-family=\"'Courier New',monospace\" font-size=\"26\" font-weight=\"bold\" fill=\"#a93226\">NOTA {}</text>\n",
        a.nota
    ));
    s.push_str("</g>\n");

    // barras: WPM bruto, WPM líquido, precisão (escala 0–100)
    let barras: [(&str, f64, &str); 3] = [
        ("WPM bruto", a.wpm_bruto, "#8a7a5c"),
        ("WPM líquido", a.wpm_liquido, "#3f5a4c"),
        ("precisão %", a.precisao, "#a93226"),
    ];
    for (i, (nome, valor, cor)) in barras.iter().enumerate() {
        let y = 140 + i * 40;
        let largura = (valor.min(100.0) / 100.0 * 330.0).round() as i64;
        s.push_str(&format!(
            "<text x=\"104\" y=\"{}\" font-family=\"'Courier New',monospace\" font-size=\"15\" fill=\"#2b2620\">{}</text>\n",
            y + 16,
            esc(nome)
        ));
        s.push_str(&format!(
            "<rect x=\"232\" y=\"{y}\" width=\"330\" height=\"20\" fill=\"#e7dcc0\" stroke=\"#c9b98f\"/>\n"
        ));
        s.push_str(&format!(
            "<rect x=\"232\" y=\"{y}\" width=\"{largura}\" height=\"20\" fill=\"{cor}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"572\" y=\"{}\" font-family=\"'Courier New',monospace\" font-size=\"16\" font-weight=\"bold\" fill=\"#2b2620\">{}</text>\n",
            y + 16,
            fmt1(*valor)
        ));
    }
    s.push_str(&format!(
        "<text x=\"104\" y=\"268\" font-family=\"'Courier New',monospace\" font-size=\"14\" fill=\"#6b5f4c\">{} acertos · {} substituições · {} faltante · palavras certas {}/{} · {}</text>\n",
        a.acertos,
        a.substituicoes,
        a.faltantes,
        a.palavras_certas,
        a.palavras_alvo,
        esc(a.veredito)
    ));

    // mapa de calor: teclas redondas como as da máquina
    s.push_str("<text x=\"104\" y=\"300\" font-family=\"'Courier New',monospace\" font-size=\"15\" font-weight=\"bold\" fill=\"#2b2620\">mapa de calor das teclas</text>\n");
    let fileiras: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjklç", "zxcvbnm"];
    for (r, linha) in fileiras.iter().enumerate() {
        let y = 326 + r * 27;
        let x0 = 118 + r as i64 * 14;
        for (i, tecla) in linha.chars().enumerate() {
            let x = x0 + i as i64 * 27;
            let cor = cor_tecla(a, tecla);
            let tinta = if cor == "#c0392b" { "#f7f1de" } else { "#2b2620" };
            s.push_str(&format!(
                "<circle cx=\"{x}\" cy=\"{y}\" r=\"12\" fill=\"{cor}\" stroke=\"#8a7a5c\" stroke-width=\"1.5\"/>\n"
            ));
            s.push_str(&format!(
                "<text x=\"{x}\" y=\"{}\" text-anchor=\"middle\" font-family=\"'Courier New',monospace\" font-size=\"12\" fill=\"{tinta}\">{}</text>\n",
                y + 4,
                esc(&tecla.to_string())
            ));
        }
    }
    // barra de espaço
    let cor_espaco = cor_tecla(a, ' ');
    s.push_str(&format!(
        "<rect x=\"196\" y=\"418\" width=\"210\" height=\"14\" rx=\"7\" fill=\"{cor_espaco}\" stroke=\"#8a7a5c\" stroke-width=\"1.5\"/>\n"
    ));

    // teclas fracas à direita do mapa
    s.push_str("<text x=\"520\" y=\"300\" font-family=\"'Courier New',monospace\" font-size=\"15\" font-weight=\"bold\" fill=\"#a93226\">teclas fracas</text>\n");
    if a.teclas_fracas.is_empty() {
        s.push_str("<text x=\"520\" y=\"326\" font-family=\"'Courier New',monospace\" font-size=\"14\" fill=\"#2b2620\">nenhuma — folha limpa</text>\n");
    }
    for (i, t) in a.teclas_fracas.iter().take(5).enumerate() {
        let y = 326 + i * 24;
        s.push_str(&format!(
            "<text x=\"520\" y=\"{y}\" font-family=\"'Courier New',monospace\" font-size=\"14\" fill=\"#2b2620\">{} — {} erro(s) em {} toque(s) ({}%)</text>\n",
            esc(&rotulo_tecla(t.tecla)),
            t.erros,
            t.tentativas(),
            fmt1(t.taxa_erro())
        ));
    }
    s.push_str("<text x=\"774\" y=\"452\" text-anchor=\"end\" font-family=\"'Courier New',monospace\" font-size=\"12\" fill=\"#e7dcc0\">127.0.0.1:4800 · 100% local</text>\n");
    s.push_str("</svg>\n");
    s
}
