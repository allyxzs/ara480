//! Testes de integração do ARA 480 · Teclado: âncoras da demo, fórmulas,
//! mapa de calor, API (200/400/404/405), gráfico e página offline.

use ara480::exemplo::analise_demo;
use ara480::grafico::{grafico_de, grafico_svg};
use ara480::json::{analise_json, campo_numero, campo_string, textos_json};
use ara480::nucleo::{avaliar, estatisticas_texto, fmt1, relatorio_texto};
use ara480::textos::{por_id, TEXTOS};
use ara480::web::{pagina, rotear};

fn perto(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.05
}

#[test]
fn demo_ancoras() {
    let a = analise_demo();
    assert_eq!(a.caracteres_alvo, 113);
    assert_eq!(a.caracteres_digitados, 112);
    assert_eq!(a.acertos, 107);
    assert_eq!(a.substituicoes, 5);
    assert_eq!(a.excedentes, 0);
    assert_eq!(a.faltantes, 1);
    assert!(perto(a.precisao, 95.5), "precisão {}", a.precisao);
    assert!(perto(a.progresso, 99.1));
    assert!(perto(a.wpm_bruto, 35.4), "bruto {}", a.wpm_bruto);
    assert!(perto(a.wpm_liquido, 33.8), "líquido {}", a.wpm_liquido);
    assert!(perto(a.cpm_liquido, 168.9));
    assert_eq!(a.palavras_certas, 18);
    assert_eq!(a.palavras_alvo, 23);
    assert_eq!(a.nota, 64);
    assert_eq!(a.veredito, "precisa de óleo nas teclas");
}

#[test]
fn demo_relatorio_contem_valores() {
    let r = relatorio_texto(&analise_demo(), "1 · Café da manhã (fácil)");
    assert!(r.contains("WPM bruto 35,4 · WPM líquido 33,8"));
    assert!(r.contains("Precisão 95,5% — 107 acertos, 5 substituições, 0 excedentes, 1 faltante"));
    assert!(r.contains("Palavras certas: 18/23 · Nota: 64/100"));
    assert!(r.contains("é→e ×1"));
}

#[test]
fn demo_teclas_fracas_e_confusoes() {
    let a = analise_demo();
    let fracas: Vec<char> = a.teclas_fracas.iter().map(|t| t.tecla).collect();
    assert_eq!(fracas, vec!['v', 'ã', 'é', 'ó', 'u']);
    assert_eq!(a.confusoes.len(), 5);
    assert!(a.confusoes.iter().all(|c| c.vezes == 1));
    let espaco = a.teclas.iter().find(|t| t.tecla == ' ').unwrap();
    assert_eq!(espaco.erros, 0);
    assert!(espaco.acertos >= 20);
}

#[test]
fn demo_fileiras() {
    let a = analise_demo();
    let get = |nome: &str| a.fileiras.iter().find(|g| g.nome == nome).unwrap();
    assert!(perto(get("principal").precisao(), 100.0));
    assert!(perto(get("espaço").precisao(), 100.0));
    assert!(perto(get("acentos e sinais").precisao(), 25.0));
    assert!(perto(get("superior").precisao(), 97.1));
    assert!(perto(get("inferior").precisao(), 95.0));
    // dedos somam o mesmo total de toques das fileiras
    let tf: usize = a.fileiras.iter().map(|g| g.tentativas()).sum();
    let td: usize = a.dedos.iter().map(|g| g.tentativas()).sum();
    assert_eq!(tf, td);
    assert_eq!(tf, 112);
}

#[test]
fn formulas_wpm() {
    // 50 caracteres certos em 60 s = 10 palavras/minuto pela regra dos 5.
    let alvo = "a".repeat(50);
    let a = avaliar(&alvo, &alvo, 60.0).unwrap();
    assert!(perto(a.wpm_bruto, 10.0));
    assert!(perto(a.wpm_liquido, 10.0));
    assert!(perto(a.cpm_liquido, 50.0));
    // metade errada: bruto igual, líquido cai pela metade
    let digitado = format!("{}{}", "a".repeat(25), "b".repeat(25));
    let b = avaliar(&alvo, &digitado, 60.0).unwrap();
    assert!(perto(b.wpm_bruto, 10.0));
    assert!(perto(b.wpm_liquido, 5.0));
    assert!(perto(b.precisao, 50.0));
}

#[test]
fn excedentes_e_faltantes() {
    let a = avaliar("abc", "abcde", 30.0).unwrap();
    assert_eq!((a.acertos, a.excedentes, a.faltantes), (3, 2, 0));
    assert!(perto(a.precisao, 60.0));
    let b = avaliar("abcde", "ab", 30.0).unwrap();
    assert_eq!((b.acertos, b.substituicoes, b.faltantes), (2, 0, 3));
    assert!(perto(b.precisao, 100.0)); // faltante não pune a precisão
    assert!(perto(b.progresso, 40.0));
}

#[test]
fn digitado_vazio_e_validacoes() {
    let a = avaliar("abc", "", 10.0).unwrap();
    assert_eq!(a.acertos, 0);
    assert_eq!(a.precisao, 0.0);
    assert_eq!(a.nota, 0);
    assert!(avaliar("abc", "abc", -1.0).is_err());
    assert!(avaliar("abc", "abc", f64::NAN).is_err());
    assert!(avaliar("   ", "abc", 10.0).is_err());
    assert!(avaliar("abc", "abc", 90_000.0).is_err());
}

#[test]
fn nota_e_vereditos() {
    // rápido e perfeito: teto
    let alvo = "o rato roeu a roupa do rei de roma ".repeat(4);
    let a = avaliar(&alvo, &alvo, 20.0).unwrap();
    assert_eq!(a.nota, 100);
    assert_eq!(a.veredito, "fita nova, mão firme");
    // devagar e perfeito fica no meio
    let b = avaliar("abc def ghi", "abc def ghi", 120.0).unwrap();
    assert!(b.nota >= 40 && b.nota < 70, "nota {}", b.nota);
}

#[test]
fn palavras_certas_posicionais() {
    let a = avaliar("o café da manhã", "o cafe da manhã", 10.0).unwrap();
    assert_eq!(a.palavras_alvo, 4);
    assert_eq!(a.palavras_certas, 3);
}

#[test]
fn textos_embutidos() {
    assert_eq!(TEXTOS.len(), 6);
    let mut ids: Vec<u32> = TEXTOS.iter().map(|t| t.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 6);
    for t in TEXTOS {
        let e = estatisticas_texto(t.corpo);
        assert!(e.caracteres >= 100, "texto {} curto", t.id);
        assert!(e.acentuados >= 3, "texto {} sem acentos PT", t.id);
        assert!(t.corpo.ends_with('.'));
    }
    assert_eq!(por_id(1).unwrap().titulo, "Café da manhã");
    assert!(por_id(99).is_none());
    let e1 = estatisticas_texto(por_id(1).unwrap().corpo);
    assert_eq!((e1.caracteres, e1.palavras, e1.acentuados), (113, 23, 3));
}

#[test]
fn json_da_demo_e_dos_textos() {
    let j = analise_json(&analise_demo());
    assert!(j.contains("\"wpm_liquido\":33.8"), "{}", j);
    assert!(j.contains("\"precisao\":95.5"));
    assert!(j.contains("\"nota\":64"));
    assert!(j.contains("\"tecla\":\"é\""));
    let t = textos_json();
    assert!(t.contains("\"titulo\":\"Café da manhã\""));
    assert_eq!(campo_numero(&j, "nota"), Some(64.0));
    assert_eq!(campo_string(&j, "veredito").unwrap(), "precisa de óleo nas teclas");
}

#[test]
fn api_rotas_ok() {
    let (s, tipo, corpo) = rotear("GET", "/api/saude", "");
    assert_eq!(s, "200 OK");
    assert!(tipo.contains("application/json"));
    assert!(corpo.contains("\"agente\":\"ara480\""));

    let (s, _, corpo) = rotear("GET", "/api/textos", "");
    assert_eq!(s, "200 OK");
    assert!(corpo.contains("Carta antiga"));

    let (s, _, corpo) = rotear("GET", "/api/texto?id=2", "");
    assert_eq!(s, "200 OK");
    assert!(corpo.contains("O trem das seis"));

    let (s, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(s, "200 OK");
    assert!(corpo.contains("\"wpm_bruto\":35.4"));
}

#[test]
fn api_analisar() {
    let corpo = "{\"texto_id\":1,\"digitado\":\"Na cozinha, o cafe\",\"segundos\":10}";
    let (s, _, resp) = rotear("POST", "/api/analisar", corpo);
    assert_eq!(s, "200 OK", "{}", resp);
    assert!(resp.contains("\"acertos\":17"), "{}", resp); // só o é→e erra

    let corpo = "{\"alvo\":\"abc def\",\"digitado\":\"abc def\",\"segundos\":6}";
    let (s, _, resp) = rotear("POST", "/api/analisar", corpo);
    assert_eq!(s, "200 OK");
    assert!(resp.contains("\"precisao\":100.0"));
}

#[test]
fn api_erros_400_404_405() {
    assert_eq!(rotear("GET", "/api/texto", "").0, "400 Bad Request");
    assert_eq!(rotear("GET", "/api/texto?id=abc", "").0, "400 Bad Request");
    assert_eq!(rotear("GET", "/api/texto?id=99", "").0, "404 Not Found");
    assert_eq!(rotear("GET", "/nao-existe", "").0, "404 Not Found");
    assert_eq!(rotear("POST", "/api/textos", "{}").0, "405 Method Not Allowed");
    assert_eq!(rotear("GET", "/api/analisar", "").0, "405 Method Not Allowed");
    assert_eq!(rotear("DELETE", "/", "").0, "405 Method Not Allowed");
    // analisar malformado
    assert_eq!(rotear("POST", "/api/analisar", "{}").0, "400 Bad Request");
    assert_eq!(
        rotear("POST", "/api/analisar", "{\"digitado\":\"abc\"}").0,
        "400 Bad Request"
    );
    assert_eq!(
        rotear("POST", "/api/analisar", "{\"digitado\":\"abc\",\"segundos\":0,\"alvo\":\"abc\"}").0,
        "400 Bad Request"
    );
    assert_eq!(
        rotear("POST", "/api/analisar", "{\"digitado\":\"abc\",\"segundos\":5,\"texto_id\":99}").0,
        "404 Not Found"
    );
}

#[test]
fn grafico_deterministico_e_com_ancoras() {
    let g1 = grafico_svg();
    let g2 = grafico_de(&analise_demo());
    assert_eq!(g1, g2);
    assert!(g1.starts_with("<svg"));
    assert!(g1.contains("ARA 480 · Teclado"));
    assert!(g1.contains("NOTA 64"));
    assert!(g1.contains("35,4") && g1.contains("33,8") && g1.contains("95,5"));
    assert!(g1.contains("mapa de calor das teclas"));
    assert!(g1.contains("#c0392b")); // tecla em chamas (100% de erro)
    assert!(g1.contains("127.0.0.1:4800"));
}

#[test]
fn pagina_e_maquina_offline() {
    let (s, tipo, html) = rotear("GET", "/", "");
    assert_eq!(s, "200 OK");
    assert!(tipo.contains("text/html"));
    for trecho in [
        "ARA 480",
        "fita bicolor",
        "carretel",
        "folha",
        "WPM líquido",
        "/api/analisar",
        "/api/textos",
        "virar a fita",
    ] {
        assert!(html.contains(trecho), "faltou {}", trecho);
    }
    // nada de rede externa: sem CDN, sem fontes, sem http(s) para fora
    assert!(!html.contains("http://"), "página referencia http externo");
    assert!(!html.contains("https://"), "página referencia https externo");
    assert!(!html.contains("@import"));
    assert_eq!(pagina(), html);
}

#[test]
fn fmt_pt_br() {
    assert_eq!(fmt1(33.75), "33,8");
    assert_eq!(fmt1(100.0), "100,0");
    assert_eq!(fmt1(0.04), "0,0");
}
