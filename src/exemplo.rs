//! Sessão de demonstração fixa e determinística (não depende de relógio,
//! mtime nem git): o texto 1 digitado em 38 s, com os acentos esquecidos,
//! uma troca de letras em "chuva" e o ponto final faltando.

use crate::nucleo::{avaliar, Analise};
use crate::textos;

pub const DIGITADO_DEMO: &str = "Na cozinha, o cafe da manha espera na mesa enquanto a chvua bate na janela e o relogio marca sete horas em ponto";
pub const SEGUNDOS_DEMO: f64 = 38.0;

pub fn analise_demo() -> Analise {
    let texto = textos::por_id(1).expect("texto 1 existe");
    avaliar(texto.corpo, DIGITADO_DEMO, SEGUNDOS_DEMO).expect("demo válida")
}
