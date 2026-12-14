# Changelog — ARA 480 · Teclado

## 0.1.0 — 2026-12-14

- Primeira versão: teste de digitação 100% local em português, em Rust
  (só stdlib, sem crates externas).
- Seis textos de treino embutidos (fácil, médio e difícil), com acentos.
- Medição posição a posição: WPM bruto e líquido, CPM, precisão,
  progresso, palavras certas, nota 0–100 e veredito.
- Mapa de calor de teclas, teclas fracas, confusões (esperado→digitado),
  precisão por fileira e por dedo.
- CLI: `demo` determinística, `textos`, `analise` (`--texto`/`--alvo`,
  `--digitado`/`--arquivo`, `--segundos`), `grafico`, `serve`, `help`.
- Máquina de escrever no navegador em `127.0.0.1:4800`: folha pautada,
  carro que anda, fita bicolor (tinta preta ou vermelha), carretéis que
  giram, teclas redondas que esquentam com o mapa de calor, cronômetro
  de 30/60/120 s ou livre e texto próprio colado na página.
- API JSON local: `/api/saude`, `/api/textos`, `/api/texto?id=N`,
  `/api/demo`, `POST /api/analisar` (200/400/404/405).
- `assets/grafico.svg` gerado pelo próprio código e conferido byte a
  byte no CI; `demo.gif`/`print.png` (820×460) gerados com PIL a partir
  da saída real da demo (`tools/make_assets.py`).
