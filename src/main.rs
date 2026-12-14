//! CLI do ARA 480 · Teclado: demo, textos, analise, grafico, serve, help.

use std::process::ExitCode;

use ara480::exemplo::{analise_demo, DIGITADO_DEMO, SEGUNDOS_DEMO};
use ara480::grafico::grafico_svg;
use ara480::nucleo::{avaliar, estatisticas_texto, fmt1, relatorio_texto};
use ara480::textos::{self, TEXTOS};
use ara480::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 480 · Teclado — cada tecla no papel, cada erro na fita
Teste de digitação 100% local, em português: WPM, precisão e mapa de calor.

Uso:
  ara480 demo                 sessão de demonstração fixa (texto 1, 38 s)
  ara480 textos               lista os textos de treino embutidos
  ara480 analise [opções]     mede uma digitação já feita
  ara480 grafico [caminho]    gera o SVG do mapa de calor (padrão: assets/grafico.svg)
  ara480 serve [porta]        máquina de escrever em http://127.0.0.1:4800/
  ara480 help                 esta ajuda

Opções de analise:
  --texto N            usa o texto embutido nº N como alvo
  --alvo \"...\"         usa este texto como alvo
  --digitado \"...\"     o que foi digitado
  --arquivo caminho    lê o digitado de um arquivo local (UTF-8)
  --segundos N         tempo da digitação (aceita vírgula: 38,5)

Exemplos:
  ara480 analise --texto 1 --segundos 38 --digitado \"Na cozinha, o cafe...\"
  ara480 analise --alvo \"o rato roeu a roupa\" --arquivo exemplo/digitado.txt --segundos 12

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    match comando {
        "demo" => {
            let a = analise_demo();
            println!("ARA 480 · Teclado — sessão de demonstração");
            print!("{}", relatorio_texto(&a, "1 · Café da manhã (fácil)"));
            ExitCode::SUCCESS
        }
        "textos" => {
            println!("Textos de treino ({}):", TEXTOS.len());
            for t in TEXTOS {
                let e = estatisticas_texto(t.corpo);
                println!(
                    "  {} · {} ({}) — {} caracteres, {} palavras, {} acentuados, palavra média {}",
                    t.id,
                    t.titulo,
                    t.nivel,
                    e.caracteres,
                    e.palavras,
                    e.acentuados,
                    fmt1(e.tamanho_medio_palavra)
                );
                println!("      {}", t.corpo);
            }
            ExitCode::SUCCESS
        }
        "analise" => analise_cli(&args[1..]),
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {}", caminho);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui gravar {}: {}", caminho, e);
                    ExitCode::from(2)
                }
            }
        }
        "serve" => {
            let porta = match args.get(1) {
                None => PORTA_PADRAO,
                Some(p) => match p.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => {
                        eprintln!("porta inválida: {} (padrão {})", p, PORTA_PADRAO);
                        return ExitCode::from(2);
                    }
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui abrir a máquina em 127.0.0.1:{}: {}", porta, e);
                    ExitCode::from(2)
                }
            }
        }
        "help" | "--help" | "-h" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {}\n\n{}", outro, AJUDA);
            ExitCode::from(2)
        }
    }
}

fn analise_cli(args: &[String]) -> ExitCode {
    let mut texto_id: Option<u32> = None;
    let mut alvo: Option<String> = None;
    let mut digitado: Option<String> = None;
    let mut arquivo: Option<String> = None;
    let mut segundos: Option<f64> = None;

    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let valor = args.get(i + 1).cloned();
        match flag {
            "--texto" => {
                texto_id = valor.and_then(|v| v.parse().ok());
                if texto_id.is_none() {
                    eprintln!("--texto pede o número do texto (veja: ara480 textos)");
                    return ExitCode::from(2);
                }
            }
            "--alvo" => alvo = valor,
            "--digitado" => digitado = valor,
            "--arquivo" => arquivo = valor,
            "--segundos" => {
                segundos = valor.and_then(|v| v.replace(',', ".").parse().ok());
                if segundos.is_none() {
                    eprintln!("--segundos pede um número, ex.: --segundos 38,5");
                    return ExitCode::from(2);
                }
            }
            outro => {
                eprintln!("opção desconhecida: {}\n\n{}", outro, AJUDA);
                return ExitCode::from(2);
            }
        }
        i += 2;
    }

    let (alvo, titulo) = match (alvo, texto_id) {
        (Some(a), _) => (a, "texto avulso".to_string()),
        (None, Some(id)) => match textos::por_id(id) {
            Some(t) => (t.corpo.to_string(), format!("{} · {} ({})", t.id, t.titulo, t.nivel)),
            None => {
                eprintln!("texto {} não existe (veja: ara480 textos)", id);
                return ExitCode::from(2);
            }
        },
        (None, None) => {
            eprintln!("informe --texto N ou --alvo \"...\"\n\n{}", AJUDA);
            return ExitCode::from(2);
        }
    };
    let digitado = match (digitado, arquivo) {
        (Some(d), _) => d,
        (None, Some(caminho)) => match std::fs::read_to_string(&caminho) {
            Ok(conteudo) => conteudo.trim_end_matches(['\n', '\r']).to_string(),
            Err(e) => {
                eprintln!("não consegui ler {}: {}", caminho, e);
                return ExitCode::from(2);
            }
        },
        (None, None) => {
            eprintln!("informe --digitado \"...\" ou --arquivo caminho");
            return ExitCode::from(2);
        }
    };
    let segundos = match segundos {
        Some(s) => s,
        None => {
            eprintln!("informe --segundos N (o tempo que a digitação levou)");
            return ExitCode::from(2);
        }
    };

    match avaliar(&alvo, &digitado, segundos) {
        Ok(a) => {
            println!("ARA 480 · Teclado — análise");
            print!("{}", relatorio_texto(&a, &titulo));
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("análise recusada: {}", msg);
            ExitCode::from(2)
        }
    }
}

// Referências para deixar claro no binário de onde vêm os valores da demo.
#[allow(dead_code)]
fn _demo_constantes() -> (&'static str, f64) {
    (DIGITADO_DEMO, SEGUNDOS_DEMO)
}
