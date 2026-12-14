//! Núcleo de medição do Teclado: comparação posição a posição (Unicode),
//! WPM bruto/líquido, precisão, mapa de calor, confusões, fileiras e dedos.
//!
//! Definições (as mesmas na CLI, na API e na página):
//! - acerto: caractere digitado igual ao esperado na mesma posição;
//! - substituição: posição presente nos dois textos, com caracteres distintos;
//! - excedente: digitado além do fim do texto-alvo;
//! - faltante: trecho do alvo que não foi digitado (não entra na precisão);
//! - precisão = acertos / (acertos + substituições + excedentes);
//! - WPM bruto = (digitados / 5) / minutos; WPM líquido usa só os acertos
//!   (a convenção clássica de 5 caracteres por "palavra").

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct TeclaStat {
    pub tecla: char,
    pub acertos: usize,
    pub erros: usize,
}

impl TeclaStat {
    pub fn tentativas(&self) -> usize {
        self.acertos + self.erros
    }
    pub fn taxa_erro(&self) -> f64 {
        if self.tentativas() == 0 {
            0.0
        } else {
            self.erros as f64 / self.tentativas() as f64 * 100.0
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GrupoStat {
    pub nome: &'static str,
    pub acertos: usize,
    pub erros: usize,
}

impl GrupoStat {
    pub fn tentativas(&self) -> usize {
        self.acertos + self.erros
    }
    pub fn precisao(&self) -> f64 {
        if self.tentativas() == 0 {
            0.0
        } else {
            self.acertos as f64 / self.tentativas() as f64 * 100.0
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Confusao {
    pub esperado: char,
    pub digitado: char,
    pub vezes: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub alvo: String,
    pub digitado: String,
    pub segundos: f64,
    pub caracteres_alvo: usize,
    pub caracteres_digitados: usize,
    pub acertos: usize,
    pub substituicoes: usize,
    pub excedentes: usize,
    pub faltantes: usize,
    pub precisao: f64,
    pub progresso: f64,
    pub wpm_bruto: f64,
    pub wpm_liquido: f64,
    pub cpm_bruto: f64,
    pub cpm_liquido: f64,
    pub palavras_alvo: usize,
    pub palavras_digitadas: usize,
    pub palavras_certas: usize,
    pub nota: u32,
    pub veredito: &'static str,
    /// Todas as teclas tocadas, ordenadas por caractere.
    pub teclas: Vec<TeclaStat>,
    /// Teclas com erro, da pior taxa para a melhor (máx. 8).
    pub teclas_fracas: Vec<TeclaStat>,
    pub confusoes: Vec<Confusao>,
    pub fileiras: Vec<GrupoStat>,
    pub dedos: Vec<GrupoStat>,
}

pub const FILEIRAS: [&str; 6] = [
    "números",
    "superior",
    "principal",
    "inferior",
    "espaço",
    "acentos e sinais",
];

pub const DEDOS: [&str; 9] = [
    "mindinho esquerdo",
    "anelar esquerdo",
    "médio esquerdo",
    "indicador esquerdo",
    "indicador direito",
    "médio direito",
    "anelar direito",
    "mindinho direito",
    "polegar / outro",
];

/// Fileira física (QWERTY/ABNT) de um caractere, sem caixa.
pub fn fileira_de(c: char) -> &'static str {
    let c = c.to_lowercase().next().unwrap_or(c);
    match c {
        '0'..='9' => "números",
        'q' | 'w' | 'e' | 'r' | 't' | 'y' | 'u' | 'i' | 'o' | 'p' => "superior",
        'a' | 's' | 'd' | 'f' | 'g' | 'h' | 'j' | 'k' | 'l' | 'ç' => "principal",
        'z' | 'x' | 'c' | 'v' | 'b' | 'n' | 'm' => "inferior",
        ' ' => "espaço",
        _ => "acentos e sinais",
    }
}

/// Dedo esperado na digitação por toque (aproximação QWERTY/ABNT).
pub fn dedo_de(c: char) -> &'static str {
    let c = c.to_lowercase().next().unwrap_or(c);
    match c {
        '1' | 'q' | 'a' | 'z' => "mindinho esquerdo",
        '2' | 'w' | 's' | 'x' => "anelar esquerdo",
        '3' | 'e' | 'd' | 'c' => "médio esquerdo",
        '4' | '5' | 'r' | 't' | 'f' | 'g' | 'v' | 'b' => "indicador esquerdo",
        '6' | '7' | 'y' | 'u' | 'h' | 'j' | 'n' | 'm' => "indicador direito",
        '8' | 'i' | 'k' | ',' => "médio direito",
        '9' | 'o' | 'l' | '.' => "anelar direito",
        '0' | 'p' | 'ç' | ';' => "mindinho direito",
        _ => "polegar / outro",
    }
}

fn chave_tecla(c: char) -> char {
    // A tecla física é a mesma com ou sem Shift; acentos ficam como estão.
    c.to_lowercase().next().unwrap_or(c)
}

pub fn avaliar(alvo: &str, digitado: &str, segundos: f64) -> Result<Analise, String> {
    if alvo.trim().is_empty() {
        return Err("texto-alvo vazio: nada para digitar".to_string());
    }
    if !segundos.is_finite() || segundos <= 0.0 {
        return Err("segundos deve ser um número maior que zero".to_string());
    }
    if segundos > 86_400.0 {
        return Err("segundos acima de um dia: confira o cronômetro".to_string());
    }

    let alvo_chars: Vec<char> = alvo.chars().collect();
    let dig_chars: Vec<char> = digitado.chars().collect();
    let comum = alvo_chars.len().min(dig_chars.len());

    let mut acertos = 0usize;
    let mut substituicoes = 0usize;
    let mut por_tecla: BTreeMap<char, TeclaStat> = BTreeMap::new();
    let mut por_confusao: BTreeMap<(char, char), usize> = BTreeMap::new();
    let mut fileiras: Vec<GrupoStat> = FILEIRAS
        .iter()
        .map(|n| GrupoStat { nome: n, acertos: 0, erros: 0 })
        .collect();
    let mut dedos: Vec<GrupoStat> = DEDOS
        .iter()
        .map(|n| GrupoStat { nome: n, acertos: 0, erros: 0 })
        .collect();

    let registrar = |esperado: char,
                         ok: bool,
                         por_tecla: &mut BTreeMap<char, TeclaStat>,
                         fileiras: &mut Vec<GrupoStat>,
                         dedos: &mut Vec<GrupoStat>| {
        let tecla = chave_tecla(esperado);
        let stat = por_tecla
            .entry(tecla)
            .or_insert(TeclaStat { tecla, acertos: 0, erros: 0 });
        if ok {
            stat.acertos += 1;
        } else {
            stat.erros += 1;
        }
        let nome_f = fileira_de(esperado);
        if let Some(g) = fileiras.iter_mut().find(|g| g.nome == nome_f) {
            if ok { g.acertos += 1 } else { g.erros += 1 }
        }
        let nome_d = dedo_de(esperado);
        if let Some(g) = dedos.iter_mut().find(|g| g.nome == nome_d) {
            if ok { g.acertos += 1 } else { g.erros += 1 }
        }
    };

    for i in 0..comum {
        let esperado = alvo_chars[i];
        let obtido = dig_chars[i];
        if esperado == obtido {
            acertos += 1;
            registrar(esperado, true, &mut por_tecla, &mut fileiras, &mut dedos);
        } else {
            substituicoes += 1;
            *por_confusao.entry((esperado, obtido)).or_insert(0) += 1;
            registrar(esperado, false, &mut por_tecla, &mut fileiras, &mut dedos);
        }
    }
    // Excedentes contam como erro da tecla efetivamente apertada.
    for &extra in &dig_chars[comum..] {
        registrar(extra, false, &mut por_tecla, &mut fileiras, &mut dedos);
    }
    let excedentes = dig_chars.len().saturating_sub(alvo_chars.len());
    let faltantes = alvo_chars.len().saturating_sub(dig_chars.len());

    let tentativas = acertos + substituicoes + excedentes;
    let precisao = if tentativas == 0 {
        0.0
    } else {
        acertos as f64 / tentativas as f64 * 100.0
    };
    let progresso = if alvo_chars.is_empty() {
        0.0
    } else {
        comum as f64 / alvo_chars.len() as f64 * 100.0
    };
    let minutos = segundos / 60.0;
    let wpm_bruto = (dig_chars.len() as f64 / 5.0) / minutos;
    let wpm_liquido = (acertos as f64 / 5.0) / minutos;
    let cpm_bruto = dig_chars.len() as f64 / minutos;
    let cpm_liquido = acertos as f64 / minutos;

    let palavras_alvo: Vec<&str> = alvo.split_whitespace().collect();
    let palavras_digitadas: Vec<&str> = digitado.split_whitespace().collect();
    let palavras_certas = palavras_alvo
        .iter()
        .zip(palavras_digitadas.iter())
        .filter(|(a, b)| a == b)
        .count();

    // Nota: velocidade líquida (teto de 80 WPM) vale 60, precisão vale 40.
    let nota = ((wpm_liquido / 80.0).min(1.0) * 60.0 + precisao / 100.0 * 40.0).round() as u32;
    let veredito = if nota >= 85 {
        "fita nova, mão firme"
    } else if nota >= 70 {
        "carro andando bem"
    } else if nota >= 50 {
        "precisa de óleo nas teclas"
    } else {
        "devagar, tecla por tecla"
    };

    let teclas: Vec<TeclaStat> = por_tecla.into_values().collect();
    let mut teclas_fracas: Vec<TeclaStat> =
        teclas.iter().filter(|t| t.erros > 0).cloned().collect();
    teclas_fracas.sort_by(|a, b| {
        b.taxa_erro()
            .partial_cmp(&a.taxa_erro())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.erros.cmp(&a.erros))
            .then(a.tecla.cmp(&b.tecla))
    });
    teclas_fracas.truncate(8);

    let mut confusoes: Vec<Confusao> = por_confusao
        .into_iter()
        .map(|((esperado, digitado), vezes)| Confusao { esperado, digitado, vezes })
        .collect();
    confusoes.sort_by(|a, b| {
        b.vezes
            .cmp(&a.vezes)
            .then(a.esperado.cmp(&b.esperado))
            .then(a.digitado.cmp(&b.digitado))
    });

    Ok(Analise {
        alvo: alvo.to_string(),
        digitado: digitado.to_string(),
        segundos,
        caracteres_alvo: alvo_chars.len(),
        caracteres_digitados: dig_chars.len(),
        acertos,
        substituicoes,
        excedentes,
        faltantes,
        precisao,
        progresso,
        wpm_bruto,
        wpm_liquido,
        cpm_bruto,
        cpm_liquido,
        palavras_alvo: palavras_alvo.len(),
        palavras_digitadas: palavras_digitadas.len(),
        palavras_certas,
        nota,
        veredito,
        teclas,
        teclas_fracas,
        confusoes,
        fileiras,
        dedos,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct EstatisticasTexto {
    pub caracteres: usize,
    pub palavras: usize,
    pub acentuados: usize,
    pub pontuacao: usize,
    pub maiusculas: usize,
    pub digitos: usize,
    pub tamanho_medio_palavra: f64,
}

pub fn estatisticas_texto(texto: &str) -> EstatisticasTexto {
    let caracteres = texto.chars().count();
    let palavras: Vec<&str> = texto.split_whitespace().collect();
    let letras: usize = palavras.iter().map(|p| p.chars().count()).sum();
    EstatisticasTexto {
        caracteres,
        palavras: palavras.len(),
        acentuados: texto
            .chars()
            .filter(|c| "áàâãéêíóôõúüçÁÀÂÃÉÊÍÓÔÕÚÜÇ".contains(*c))
            .count(),
        pontuacao: texto.chars().filter(|c| c.is_ascii_punctuation()).count(),
        maiusculas: texto.chars().filter(|c| c.is_uppercase()).count(),
        digitos: texto.chars().filter(|c| c.is_ascii_digit()).count(),
        tamanho_medio_palavra: if palavras.is_empty() {
            0.0
        } else {
            letras as f64 / palavras.len() as f64
        },
    }
}

/// Número com vírgula decimal, do jeito que se lê em pt-BR.
pub fn fmt1(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}

pub fn rotulo_tecla(c: char) -> String {
    match c {
        ' ' => "␣".to_string(),
        '\n' => "↵".to_string(),
        '\t' => "⇥".to_string(),
        _ => c.to_string(),
    }
}

/// Relatório de texto puro (CLI demo/analise), determinístico.
pub fn relatorio_texto(a: &Analise, titulo: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!("Texto: {} ({} caracteres, {} palavras)\n", titulo, a.caracteres_alvo, a.palavras_alvo));
    s.push_str(&format!("Alvo:     {}\n", a.alvo));
    s.push_str(&format!("Digitado: {}\n", a.digitado));
    s.push_str(&format!("Tempo: {} s · progresso {}%\n", fmt1(a.segundos), fmt1(a.progresso)));
    s.push_str(&format!(
        "WPM bruto {} · WPM líquido {} · CPM líquido {}\n",
        fmt1(a.wpm_bruto),
        fmt1(a.wpm_liquido),
        fmt1(a.cpm_liquido)
    ));
    let plural = |n: usize, sing: &str, plur: &str| {
        if n == 1 { sing.to_string() } else { plur.to_string() }
    };
    s.push_str(&format!(
        "Precisão {}% — {} {}, {} {}, {} {}, {} {}\n",
        fmt1(a.precisao),
        a.acertos,
        plural(a.acertos, "acerto", "acertos"),
        a.substituicoes,
        plural(a.substituicoes, "substituição", "substituições"),
        a.excedentes,
        plural(a.excedentes, "excedente", "excedentes"),
        a.faltantes,
        plural(a.faltantes, "faltante", "faltantes")
    ));
    s.push_str(&format!(
        "Palavras certas: {}/{} · Nota: {}/100 — {}\n",
        a.palavras_certas, a.palavras_alvo, a.nota, a.veredito
    ));
    if a.teclas_fracas.is_empty() {
        s.push_str("Teclas fracas: nenhuma — folha limpa.\n");
    } else {
        let lista: Vec<String> = a
            .teclas_fracas
            .iter()
            .map(|t| {
                format!(
                    "{} ({} erro(s)/{} toque(s), {}%)",
                    rotulo_tecla(t.tecla),
                    t.erros,
                    t.tentativas(),
                    fmt1(t.taxa_erro())
                )
            })
            .collect();
        s.push_str(&format!("Teclas fracas: {}\n", lista.join(" · ")));
    }
    if !a.confusoes.is_empty() {
        let lista: Vec<String> = a
            .confusoes
            .iter()
            .map(|c| {
                format!(
                    "{}→{} ×{}",
                    rotulo_tecla(c.esperado),
                    rotulo_tecla(c.digitado),
                    c.vezes
                )
            })
            .collect();
        s.push_str(&format!("Confusões: {}\n", lista.join(" · ")));
    }
    let fileiras: Vec<String> = a
        .fileiras
        .iter()
        .filter(|g| g.tentativas() > 0)
        .map(|g| format!("{} {}%", g.nome, fmt1(g.precisao())))
        .collect();
    s.push_str(&format!("Precisão por fileira: {}\n", fileiras.join(" · ")));
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn perfeito_da_cem_por_cento() {
        let a = avaliar("abc def", "abc def", 60.0).unwrap();
        assert_eq!(a.acertos, 7);
        assert_eq!(a.precisao, 100.0);
        assert_eq!(a.palavras_certas, 2);
    }

    #[test]
    fn rejeita_tempo_zero() {
        assert!(avaliar("abc", "abc", 0.0).is_err());
        assert!(avaliar("", "abc", 10.0).is_err());
    }

    #[test]
    fn fileiras_e_dedos() {
        assert_eq!(fileira_de('q'), "superior");
        assert_eq!(fileira_de('ç'), "principal");
        assert_eq!(fileira_de(' '), "espaço");
        assert_eq!(dedo_de('f'), "indicador esquerdo");
        assert_eq!(dedo_de('j'), "indicador direito");
    }
}
