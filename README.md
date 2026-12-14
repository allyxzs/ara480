<p align="center">
  <img src="assets/logo.svg" width="120" alt="Logo do ARA 480 · Teclado: máquina de escrever verde com folha pautada e fita bicolor">
</p>

# ARA 480 · Teclado

> **Cada tecla no papel, cada erro na fita.**

![Demonstração do ARA 480 · Teclado: a folha sendo datilografada, os erros em vermelho e o carimbo da nota](assets/demo.gif)

`Rust (só stdlib)` · `100% local e privado` · `127.0.0.1:4800` · `sem crates externas` · `MIT`

Teste de digitação em português que roda inteiro na sua máquina: seis textos
de treino com acentos, **WPM bruto e líquido**, **precisão**, **mapa de calor
de teclas**, teclas fracas, confusões (esperado→digitado) e precisão por
fileira e por dedo — numa máquina de escrever de papel pautado e fita
bicolor, com carro que anda, carretéis que giram e teclas redondas que
esquentam onde você tropeça. Nenhum dado sai do computador: não há conta,
nuvem, telemetria nem fonte externa.

![Print da máquina de escrever do ARA 480 com a folha da demonstração e o carimbo NOTA 64](assets/print.png)

![Gráfico SVG da sessão de demonstração: barras de WPM e precisão e o mapa de calor das teclas](assets/grafico.svg)

## O que ele mede

A comparação é **posição a posição** (caractere Unicode a caractere), igual
na CLI, na API e na página:

| Medida | Definição |
|---|---|
| Acerto | caractere digitado igual ao esperado na mesma posição |
| Substituição | posição presente nos dois textos, com caracteres distintos |
| Excedente | digitado além do fim do texto-alvo |
| Faltante | trecho do alvo não digitado (não pune a precisão) |
| Precisão | acertos ÷ (acertos + substituições + excedentes) |
| WPM bruto | (caracteres digitados ÷ 5) ÷ minutos |
| WPM líquido | (acertos ÷ 5) ÷ minutos — a convenção clássica de 5 caracteres por “palavra” |
| CPM líquido | acertos por minuto |
| Palavras certas | palavras idênticas na mesma posição do texto |
| Nota (0–100) | velocidade líquida (teto de 80 WPM) vale 60; precisão vale 40 |
| Mapa de calor | acertos/erros por tecla esperada (caixa ignorada; acentos contam como tecla própria) |
| Confusões | pares esperado→digitado, do mais frequente ao menos |
| Fileiras e dedos | precisão por fileira física (números, superior, principal, inferior, espaço, acentos e sinais) e por dedo na digitação por toque QWERTY/ABNT |

Vereditos da nota: **85+** “fita nova, mão firme” · **70+** “carro andando
bem” · **50+** “precisa de óleo nas teclas” · abaixo, “devagar, tecla por
tecla”.

## Demonstração (valores reais)

`./bin/ara480 demo` roda uma sessão fixa e determinística — o texto 1
digitado em 38 s, com os acentos esquecidos, uma troca em “chuva” e o ponto
final faltando. Não depende de relógio, mtime nem git:

```text
ARA 480 · Teclado — sessão de demonstração
Texto: 1 · Café da manhã (fácil) (113 caracteres, 23 palavras)
Alvo:     Na cozinha, o café da manhã espera na mesa enquanto a chuva bate na janela e o relógio marca sete horas em ponto.
Digitado: Na cozinha, o cafe da manha espera na mesa enquanto a chvua bate na janela e o relogio marca sete horas em ponto
Tempo: 38,0 s · progresso 99,1%
WPM bruto 35,4 · WPM líquido 33,8 · CPM líquido 168,9
Precisão 95,5% — 107 acertos, 5 substituições, 0 excedentes, 1 faltante
Palavras certas: 18/23 · Nota: 64/100 — precisa de óleo nas teclas
Teclas fracas: v (1 erro(s)/1 toque(s), 100,0%) · ã (1 erro(s)/1 toque(s), 100,0%) · é (1 erro(s)/1 toque(s), 100,0%) · ó (1 erro(s)/1 toque(s), 100,0%) · u (1 erro(s)/2 toque(s), 50,0%)
Confusões: u→v ×1 · v→u ×1 · ã→a ×1 · é→e ×1 · ó→o ×1
Precisão por fileira: superior 97,1% · principal 100,0% · inferior 95,0% · espaço 100,0% · acentos e sinais 25,0%
```

A leitura é direta: a mão está rápida (33,8 WPM líquidos), mas **os acentos
são o ponto fraco** — a fileira “acentos e sinais” ficou em 25,0%.

## Textos de treino

Embutidos no binário (offline), todos em português e com acentos:

| # | Título | Nível | Caracteres | Palavras | Acentuados |
|---|---|---|---|---|---|
| 1 | Café da manhã | fácil | 113 | 23 | 3 |
| 2 | O trem das seis | fácil | 119 | 22 | 3 |
| 3 | Na biblioteca | médio | 132 | 21 | 3 |
| 4 | Feira de sábado | médio | 133 | 24 | 3 |
| 5 | Código limpo | difícil | 129 | 23 | 6 |
| 6 | Carta antiga | difícil | 124 | 24 | 4 |

`./bin/ara480 textos` lista todos com o corpo completo. Na página dá para
colar um **texto seu** — ele fica só naquela aba e é analisado localmente.

## Como rodar

Pré-requisito: Rust (`cargo`) instalado. Nenhuma crate é baixada — só a
stdlib.

```sh
cargo build --release
./bin/ara480 demo        # sessão de demonstração
./bin/ara480 serve       # máquina em http://127.0.0.1:4800/
./bin/ara480 help        # todos os comandos
```

Ou pelo Makefile: `make demo`, `make serve`, `make test`, `make grafico`,
`make assets`, `make check` (testes + gráfico conferido byte a byte).

### CLI

```text
ara480 demo                 sessão de demonstração fixa (texto 1, 38 s)
ara480 textos               lista os textos de treino embutidos
ara480 analise [opções]     mede uma digitação já feita
ara480 grafico [caminho]    gera o SVG do mapa de calor (padrão: assets/grafico.svg)
ara480 serve [porta]        máquina de escrever em http://127.0.0.1:4800/
ara480 help                 ajuda
```

Opções de `analise`: `--texto N` ou `--alvo "..."`, `--digitado "..."` ou
`--arquivo caminho` (UTF-8 local), `--segundos N` (aceita vírgula: `38,5`).

Exemplo com arquivo (o `exemplo/digitado.txt` do repositório reproduz a
demo):

```sh
./bin/ara480 analise --texto 1 --segundos 38 --arquivo exemplo/digitado.txt
```

Exemplo com texto avulso — saída real:

```sh
./bin/ara480 analise --alvo "a prática leva à perfeição" \
  --digitado "a pratica leva a perfeicao" --segundos 9
```

```text
WPM bruto 34,7 · WPM líquido 29,3 · CPM líquido 146,7
Precisão 84,6% — 22 acertos, 4 substituições, 0 excedentes, 0 faltantes
Palavras certas: 2/5 · Nota: 56/100 — precisa de óleo nas teclas
Confusões: à→a ×1 · á→a ×1 · ã→a ×1 · ç→c ×1
```

## A máquina no navegador

`./bin/ara480 serve` abre **só em `127.0.0.1:4800`** uma máquina de escrever
desenhada à mão (CSS/SVG, fontes do sistema, zero CDN):

- **folha pautada** com margem vermelha: o texto aparece em cinza, o acerto
  sai em tinta forte, o erro em fundo vermelho, e o cursor pisca na próxima
  letra;
- **carro e rolo** que deslizam conforme o progresso; a **alavanca** do
  carro começa uma folha nova;
- **fita bicolor** com carretéis que giram a cada tecla — e o botão
  “virar a fita” troca a tinta entre **preta e vermelha**;
- **contadores tipo odômetro** ao vivo: segundos, WPM líquido, precisão e
  progresso da folha;
- **teclas redondas** que afundam ao digitar e, no fim, **esquentam** com o
  mapa de calor (verde → amarelo → laranja → vermelho);
- fichas de papelão para escolher o texto e o tempo (**30 s, 60 s, 120 s ou
  livre**); o relógio começa na primeira tecla e o backspace conta como
  correção no laudo;
- ao encerrar, o **carimbo** da nota cai na folha e o **laudo grampeado**
  mostra teclas fracas, confusões, precisão por fileira e o dedo que mais
  tropeçou.

## API JSON (local)

| Rota | Método | Resposta |
|---|---|---|
| `/` | GET | a máquina de escrever (HTML offline) |
| `/api/saude` | GET | `{"ok":true,"agente":"ara480","nome":"Teclado","porta":4800}` |
| `/api/textos` | GET | os 6 textos com estatísticas |
| `/api/texto?id=N` | GET | um texto (400 sem `id`, 404 se não existir) |
| `/api/demo` | GET | a análise da sessão de demonstração |
| `/api/analisar` | POST | análise completa da digitação enviada |

```sh
curl -s http://127.0.0.1:4800/api/texto?id=2
curl -s -X POST http://127.0.0.1:4800/api/analisar \
  -H 'Content-Type: application/json' \
  -d '{"texto_id":1,"digitado":"Na cozinha, o cafe","segundos":10}'
```

O POST aceita `texto_id` **ou** `alvo` (texto livre), mais `digitado` e
`segundos`. A resposta traz `wpm_bruto`, `wpm_liquido`, `cpm_bruto`,
`cpm_liquido`, `precisao`, `progresso`, `acertos`, `substituicoes`,
`excedentes`, `faltantes`, `palavras_certas`, `nota`, `veredito`, `teclas`
(mapa de calor), `teclas_fracas`, `confusoes`, `fileiras` e `dedos`.
Erros são JSON com `400` (pedido malformado), `404` (rota ou texto
inexistente) e `405` (método errado numa rota conhecida).

## Testes

```sh
cargo test
```

22 testes (5 unitários + 17 de integração) cobrem as âncoras da demo
(107 acertos, 95,5%, 33,8 WPM líquidos, nota 64), as fórmulas de WPM,
excedentes/faltantes, validações, textos embutidos, JSON com acentos e
escapes `\uXXXX`, as rotas da API com 200/400/404/405, o gráfico
determinístico e a página sem nenhuma referência externa. O CI
(`.github/workflows/ci.yml`, ubuntu-24.04) roda os testes, a demo e confere
`assets/grafico.svg` **byte a byte** contra o gerado pelo código.

`assets/demo.gif` e `assets/print.png` (820×460) são gerados por
`tools/make_assets.py` (PIL) a partir da saída real de `./bin/ara480 demo`.

## Estrutura

```text
ara480/
├── Cargo.toml / Cargo.lock   # sem dependências; lock versão 3
├── Makefile                  # build, test, demo, serve, grafico, assets, check
├── bin/ara480                # lançador (usa o release ou compila com cargo)
├── exemplo/digitado.txt      # digitação da demo, para o analise --arquivo
├── src/
│   ├── main.rs               # CLI: demo, textos, analise, grafico, serve, help
│   ├── nucleo.rs             # medição: WPM, precisão, calor, fileiras, dedos
│   ├── textos.rs             # os 6 textos PT embutidos
│   ├── exemplo.rs            # sessão de demonstração determinística
│   ├── json.rs               # JSON mínimo (escapar, montar, ler campos)
│   ├── grafico.rs            # SVG do mapa de calor, desenhado pelo código
│   └── web.rs                # servidor 127.0.0.1 + máquina de escrever
├── tests/integracao.rs
├── tools/make_assets.py      # demo.gif/print.png via PIL, da saída da demo
└── assets/                   # logo.svg, demo.gif, print.png, grafico.svg
```

## Privacidade

Tudo é local: o servidor escuta apenas em `127.0.0.1`, a página não carrega
nada de fora (sem CDN, sem fontes externas) e o texto que você cola fica na
aba. Não há rede, contas, histórico salvo nem telemetria — fechou a página,
acabou a sessão.

## Limitações honestas

- A comparação é **posicional**: pular uma letra no começo desloca o resto e
  gera uma cascata de substituições (é assim que a maioria dos testes de
  digitação simples mede, mas não é um alinhamento inteligente tipo diff).
- O mapa de calor credita o erro à **tecla esperada**; acentos compostos
  (tecla morta + vogal) contam como um caractere só, sem separar os toques.
- Fileiras e dedos seguem o QWERTY/ABNT comum; layouts diferentes (Dvorak,
  Colemak, teclados 60% etc.) vão mapear alguns dedos errado.
- Não há histórico entre sessões nem ranking: cada folha é uma folha.
- O servidor é propositalmente simples (uma conexão por vez, HTTP/1.1 com
  `Connection: close`) — feito para uso local, não para expor na rede.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
