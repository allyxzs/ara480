//! JSON mínimo, só stdlib: escapar, montar as respostas da API e ler os
//! campos string/número do corpo de um POST (com escapes \uXXXX).

use crate::nucleo::{estatisticas_texto, Analise};
use crate::textos::{Texto, TEXTOS};

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn num(v: f64) -> String {
    // Uma casa decimal, ponto decimal (JSON), sem "-0.0".
    let v = if v == 0.0 { 0.0 } else { v };
    format!("{:.1}", v)
}

pub fn texto_json(t: &Texto) -> String {
    let e = estatisticas_texto(t.corpo);
    format!(
        "{{\"id\":{},\"titulo\":\"{}\",\"nivel\":\"{}\",\"corpo\":\"{}\",\"caracteres\":{},\"palavras\":{},\"acentuados\":{},\"pontuacao\":{},\"maiusculas\":{},\"digitos\":{}}}",
        t.id,
        escapar(t.titulo),
        escapar(t.nivel),
        escapar(t.corpo),
        e.caracteres,
        e.palavras,
        e.acentuados,
        e.pontuacao,
        e.maiusculas,
        e.digitos
    )
}

pub fn textos_json() -> String {
    let itens: Vec<String> = TEXTOS.iter().map(texto_json).collect();
    format!("{{\"textos\":[{}]}}", itens.join(","))
}

pub fn analise_json(a: &Analise) -> String {
    let teclas: Vec<String> = a
        .teclas
        .iter()
        .map(|t| {
            format!(
                "{{\"tecla\":\"{}\",\"acertos\":{},\"erros\":{},\"taxa_erro\":{}}}",
                escapar(&t.tecla.to_string()),
                t.acertos,
                t.erros,
                num(t.taxa_erro())
            )
        })
        .collect();
    let fracas: Vec<String> = a
        .teclas_fracas
        .iter()
        .map(|t| {
            format!(
                "{{\"tecla\":\"{}\",\"acertos\":{},\"erros\":{},\"taxa_erro\":{}}}",
                escapar(&t.tecla.to_string()),
                t.acertos,
                t.erros,
                num(t.taxa_erro())
            )
        })
        .collect();
    let confusoes: Vec<String> = a
        .confusoes
        .iter()
        .map(|c| {
            format!(
                "{{\"esperado\":\"{}\",\"digitado\":\"{}\",\"vezes\":{}}}",
                escapar(&c.esperado.to_string()),
                escapar(&c.digitado.to_string()),
                c.vezes
            )
        })
        .collect();
    let grupos = |gs: &[crate::nucleo::GrupoStat]| -> String {
        gs.iter()
            .map(|g| {
                format!(
                    "{{\"nome\":\"{}\",\"acertos\":{},\"erros\":{},\"precisao\":{}}}",
                    escapar(g.nome),
                    g.acertos,
                    g.erros,
                    num(g.precisao())
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "{{\"alvo\":\"{}\",\"digitado\":\"{}\",\"segundos\":{},\"caracteres_alvo\":{},\"caracteres_digitados\":{},\"acertos\":{},\"substituicoes\":{},\"excedentes\":{},\"faltantes\":{},\"precisao\":{},\"progresso\":{},\"wpm_bruto\":{},\"wpm_liquido\":{},\"cpm_bruto\":{},\"cpm_liquido\":{},\"palavras_alvo\":{},\"palavras_digitadas\":{},\"palavras_certas\":{},\"nota\":{},\"veredito\":\"{}\",\"teclas\":[{}],\"teclas_fracas\":[{}],\"confusoes\":[{}],\"fileiras\":[{}],\"dedos\":[{}]}}",
        escapar(&a.alvo),
        escapar(&a.digitado),
        num(a.segundos),
        a.caracteres_alvo,
        a.caracteres_digitados,
        a.acertos,
        a.substituicoes,
        a.excedentes,
        a.faltantes,
        num(a.precisao),
        num(a.progresso),
        num(a.wpm_bruto),
        num(a.wpm_liquido),
        num(a.cpm_bruto),
        num(a.cpm_liquido),
        a.palavras_alvo,
        a.palavras_digitadas,
        a.palavras_certas,
        a.nota,
        escapar(a.veredito),
        teclas.join(","),
        fracas.join(","),
        confusoes.join(","),
        grupos(&a.fileiras),
        grupos(&a.dedos)
    )
}

/// Posição logo depois de `"chave" :` no corpo, se existir.
fn depois_da_chave<'a>(corpo: &'a str, chave: &str) -> Option<&'a str> {
    let padrao = format!("\"{}\"", chave);
    let inicio = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[inicio..].trim_start();
    let resto = resto.strip_prefix(':')?;
    Some(resto.trim_start())
}

pub fn campo_string(corpo: &str, chave: &str) -> Option<String> {
    let resto = depois_da_chave(corpo, chave)?;
    let mut chars = resto.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000C}'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    if hex.len() != 4 {
                        return None;
                    }
                    let mut code = u32::from_str_radix(&hex, 16).ok()?;
                    // Par substituto (emoji etc.): junta com o próximo \uXXXX.
                    if (0xD800..0xDC00).contains(&code) {
                        let resto2: String = chars.by_ref().take(6).collect();
                        if resto2.len() == 6 && resto2.starts_with("\\u") {
                            let baixo = u32::from_str_radix(&resto2[2..], 16).ok()?;
                            code = 0x10000 + ((code - 0xD800) << 10) + (baixo - 0xDC00);
                        } else {
                            return None;
                        }
                    }
                    out.push(char::from_u32(code)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

pub fn campo_numero(corpo: &str, chave: &str) -> Option<f64> {
    let resto = depois_da_chave(corpo, chave)?;
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(resto.len());
    if fim == 0 {
        return None;
    }
    resto[..fim].parse::<f64>().ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_string_com_acentos_e_escape() {
        let corpo = r#"{"digitado":"café \"manhã\" ç","segundos":38.5}"#;
        assert_eq!(campo_string(corpo, "digitado").unwrap(), "café \"manhã\" ç");
        assert_eq!(campo_numero(corpo, "segundos").unwrap(), 38.5);
        assert_eq!(campo_string(corpo, "segundos"), None);
        assert_eq!(campo_numero(corpo, "digitado"), None);
    }

    #[test]
    fn le_unicode_escape() {
        assert_eq!(campo_string(r#"{"a":"caf\u00e9"}"#, "a").unwrap(), "café");
    }
}
