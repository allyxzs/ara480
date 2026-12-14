//! Textos de treino em português, embutidos no binário (offline).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Texto {
    pub id: u32,
    pub titulo: &'static str,
    pub nivel: &'static str,
    pub corpo: &'static str,
}

pub const TEXTOS: &[Texto] = &[
    Texto {
        id: 1,
        titulo: "Café da manhã",
        nivel: "fácil",
        corpo: "Na cozinha, o café da manhã espera na mesa enquanto a chuva bate na janela e o relógio marca sete horas em ponto.",
    },
    Texto {
        id: 2,
        titulo: "O trem das seis",
        nivel: "fácil",
        corpo: "O trem das seis atravessa a ponte devagar, com as janelas acesas e o apito curto anunciando a próxima estação da linha.",
    },
    Texto {
        id: 3,
        titulo: "Na biblioteca",
        nivel: "médio",
        corpo: "Entre prateleiras altas, a bibliotecária carimba cada livro com paciência, anota o prazo no cartão e sorri para quem chega atrasado.",
    },
    Texto {
        id: 4,
        titulo: "Feira de sábado",
        nivel: "médio",
        corpo: "Na feira de sábado há laranja, mamão, cheiro-verde e pastel de queijo; a freguesia pechincha, prova a fruta e enche a sacola de pano.",
    },
    Texto {
        id: 5,
        titulo: "Código limpo",
        nivel: "difícil",
        corpo: "Quem escreve código limpo nomeia bem cada função, apaga o que não usa, testa o caminho difícil e deixa o próximo leitor respirar.",
    },
    Texto {
        id: 6,
        titulo: "Carta antiga",
        nivel: "difícil",
        corpo: "Querida avó: a horta floresceu, o limoeiro deu frutos outra vez e o coração da casa bate no ritmo manso das tardes de verão.",
    },
];

pub fn por_id(id: u32) -> Option<&'static Texto> {
    TEXTOS.iter().find(|t| t.id == id)
}
