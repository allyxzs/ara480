//! Servidor web local (só 127.0.0.1) e a página da máquina de escrever.
//! Sem CDN, sem fontes externas: 100% offline, CSS/SVG desenhados à mão.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::analise_demo;
use crate::json::{analise_json, campo_numero, campo_string, texto_json, textos_json};
use crate::nucleo::avaliar;
use crate::textos;

pub const PORTA_PADRAO: u16 = 4800;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 480 · Teclado — máquina em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    // Lê cabeçalhos + corpo inteiro (Content-Length), com teto de 256 KiB.
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or("")
        .to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (
        status,
        JSON,
        format!("{{\"erro\":\"{}\"}}", crate::json::escapar(msg)),
    )
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
/// `caminho` pode trazer a query string (ex.: /api/texto?id=2).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let (rota, query) = match caminho.split_once('?') {
        Some((r, q)) => (r, q),
        None => (caminho, ""),
    };
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/saude") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"agente\":\"ara480\",\"nome\":\"Teclado\",\"porta\":4800}".to_string(),
        ),
        ("GET", "/api/textos") => ("200 OK", JSON, textos_json()),
        ("GET", "/api/texto") => {
            let id = query
                .split('&')
                .find_map(|par| par.strip_prefix("id="))
                .and_then(|v| v.parse::<u32>().ok());
            match id {
                None => erro("400 Bad Request", "informe ?id=N com o número do texto"),
                Some(id) => match textos::por_id(id) {
                    Some(t) => ("200 OK", JSON, texto_json(t)),
                    None => erro("404 Not Found", "texto não existe na gaveta"),
                },
            }
        }
        ("GET", "/api/demo") => ("200 OK", JSON, analise_json(&analise_demo())),
        ("POST", "/api/analisar") => analisar_post(corpo),
        (_, "/") | (_, "/api/saude") | (_, "/api/textos") | (_, "/api/texto")
        | (_, "/api/demo") | (_, "/api/analisar") => {
            erro("405 Method Not Allowed", "método não permitido nesta tecla")
        }
        _ => erro("404 Not Found", "caminho não encontrado na máquina"),
    }
}

fn analisar_post(corpo: &str) -> (&'static str, &'static str, String) {
    let digitado = match campo_string(corpo, "digitado") {
        Some(d) => d,
        None => {
            return erro(
                "400 Bad Request",
                "envie JSON com digitado (texto), segundos e texto_id ou alvo",
            )
        }
    };
    let segundos = match campo_numero(corpo, "segundos") {
        Some(s) => s,
        None => return erro("400 Bad Request", "envie segundos (número maior que zero)"),
    };
    let alvo = if let Some(alvo) = campo_string(corpo, "alvo") {
        alvo
    } else if let Some(id) = campo_numero(corpo, "texto_id") {
        match textos::por_id(id as u32) {
            Some(t) if (id as u32) as f64 == id => t.corpo.to_string(),
            _ => return erro("404 Not Found", "texto_id não existe na gaveta"),
        }
    } else {
        return erro("400 Bad Request", "envie texto_id ou alvo");
    };
    match avaliar(&alvo, &digitado, segundos) {
        Ok(a) => ("200 OK", JSON, analise_json(&a)),
        Err(msg) => erro("400 Bad Request", &msg),
    }
}

pub fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 480 · Teclado — cada tecla no papel, cada erro na fita</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; color:#2b2620; font-family: Georgia,'Times New Roman',serif;
    background:
      repeating-linear-gradient(90deg, rgba(0,0,0,.16) 0 2px, transparent 2px 148px),
      repeating-linear-gradient(0deg,#7a5733 0 58px,#6e4f30 58px 60px); }
  .mesa { max-width:1020px; margin:0 auto; padding:22px 16px 42px; }
  .plaquinha { display:flex; justify-content:space-between; align-items:flex-end; gap:16px;
    color:#f3e9d2; text-shadow:0 1px 2px rgba(0,0,0,.6); margin:2px 4px 14px; }
  .plaquinha h1 { margin:0; font-size:34px; letter-spacing:.5px; }
  .plaquinha h1 .num { font-family:'Courier New',monospace; color:#e8c877; }
  .plaquinha p { margin:4px 0 0; font-style:italic; }
  .plaquinha .local { font-family:'Courier New',monospace; font-size:13px; text-align:right;
    border:1px solid #c9b98f; padding:6px 10px; background:rgba(38,34,30,.55); }
  /* fichas de papelão com os textos e o tempo */
  .fichas { display:flex; flex-wrap:wrap; gap:8px; margin-bottom:14px; }
  .ficha { font-family:'Courier New',monospace; font-size:13px; cursor:pointer;
    background:#efe3c2; border:1px solid #b39b63; border-bottom:4px solid #b39b63;
    padding:7px 11px; color:#4a3f2a; }
  .ficha:hover { background:#f7efD6; }
  .ficha.ativa { background:#fff8e2; border-color:#a93226; border-bottom-color:#a93226; color:#7c241a; font-weight:bold; }
  .ficha.tempo { background:#e2d7ba; border-radius:20px; }
  .ficha.tempo.ativa { background:#2e4638; color:#f3e9d2; border-color:#16241b; }
  .separador { align-self:center; color:#e8c877; font-family:'Courier New',monospace; font-size:12px; }
  /* folha pautada saindo da máquina */
  .folha-wrap { position:relative; margin:0 34px; }
  .folha { position:relative; background:#fbf6e6; min-height:216px; cursor:text;
    padding:26px 34px 30px 64px; box-shadow:0 10px 26px rgba(0,0,0,.45), inset 0 0 60px rgba(180,150,90,.18);
    background-image: repeating-linear-gradient(0deg, transparent 0 33px, #b9c8d4 33px 34px);
    background-position: 0 14px; }
  .folha::before { content:""; position:absolute; top:0; bottom:0; left:48px; width:2px; background:#d98a80; }
  .folha::after { content:""; position:absolute; top:-7px; left:0; right:0; height:8px;
    background: radial-gradient(circle at 8px 8px, transparent 6px, #fbf6e6 6.5px); background-size:22px 8px; }
  .folha .cabecalho { font-family:'Courier New',monospace; font-size:12px; letter-spacing:2px;
    color:#8a7a5c; text-transform:uppercase; margin-bottom:10px; display:flex; justify-content:space-between; }
  #texto { font-family:'Courier New',Courier,monospace; font-size:23px; line-height:34px;
    letter-spacing:.5px; white-space:pre-wrap; word-break:break-word; }
  #texto .pendente { color:#a99c80; }
  #texto .certo { color:#26221e; font-weight:bold; }
  body.fita-vermelha #texto .certo { color:#a93226; }
  #texto .errado { color:#fff; background:#c0392b; border-radius:2px; }
  #texto .atual { border-bottom:3px solid #a93226; animation:pisca 1s steps(1) infinite; }
  @keyframes pisca { 50% { border-bottom-color:transparent; } }
  #carimbo { display:none; position:absolute; right:26px; bottom:20px; transform:rotate(-7deg);
    border:4px double #a93226; color:#a93226; padding:8px 16px; text-align:center;
    font-family:'Courier New',monospace; font-weight:bold; background:rgba(251,246,230,.82); }
  #carimbo .nota { font-size:30px; line-height:1; }
  #carimbo .veredito { font-size:12px; letter-spacing:1px; }
  /* carro, régua e botões do rolo */
  .carro { position:relative; margin:-4px 6px 0; transition:transform .25s ease; }
  .rolo { height:30px; border-radius:15px; background:linear-gradient(0deg,#171512,#3a362f 45%,#171512);
    box-shadow:0 4px 8px rgba(0,0,0,.5); position:relative; }
  .rolo::before,.rolo::after { content:""; position:absolute; top:50%; width:44px; height:44px;
    margin-top:-22px; border-radius:50%; background:radial-gradient(circle,#4a463e 0 34%,#26221e 36% 70%,#100e0c 72%);
    box-shadow:0 3px 6px rgba(0,0,0,.55); }
  .rolo::before { left:-26px; } .rolo::after { right:-26px; }
  .regua { height:16px; margin:3px 18px 0; background:#c8c2b2; border:1px solid #8a8574;
    background-image:repeating-linear-gradient(90deg,#5c574a 0 1px,transparent 1px 10px);
    background-size:100% 7px; background-repeat:no-repeat; }
  .alavanca { position:absolute; left:-6px; top:-34px; width:96px; height:12px; border-radius:6px;
    background:linear-gradient(0deg,#8f8a7c,#d8d2c2); transform:rotate(-24deg); transform-origin:right center;
    cursor:pointer; border:1px solid #6b675c; }
  .alavanca::before { content:""; position:absolute; left:-14px; top:-7px; width:24px; height:24px;
    border-radius:50%; background:radial-gradient(circle at 35% 35%,#5a554b,#211e1a); }
  /* corpo esmaltado da máquina */
  .corpo { background:linear-gradient(180deg,#33503f,#22382c 55%,#182a20); border-radius:18px 18px 26px 26px;
    box-shadow:0 22px 44px rgba(0,0,0,.55), inset 0 2px 0 rgba(255,255,255,.18);
    padding:16px 30px 24px; margin-top:8px; position:relative; }
  .marca { text-align:center; color:#e8c877; letter-spacing:6px; font-size:15px; margin:2px 0 10px;
    font-family:Georgia,serif; text-transform:uppercase; }
  .marca b { font-family:'Courier New',monospace; letter-spacing:2px; }
  /* fita bicolor e carretéis */
  .fita { display:flex; align-items:center; gap:0; margin:0 46px 12px; }
  .carretel { width:56px; height:56px; flex:0 0 56px; border-radius:50%; position:relative;
    background:radial-gradient(circle,#d8d2c2 0 12%,#26221e 13% 62%,#4a463e 64% 100%);
    box-shadow:0 3px 7px rgba(0,0,0,.5); transition:transform .18s ease; }
  .carretel::before,.carretel::after { content:""; position:absolute; inset:9px; border-radius:50%;
    border:3px dashed rgba(216,210,194,.55); }
  .carretel::after { inset:19px; }
  .tira { flex:1; height:22px; border-top:11px solid #26221e; border-bottom:11px solid #a93226;
    box-shadow:0 2px 4px rgba(0,0,0,.45); position:relative; }
  .tira::after { content:""; position:absolute; left:50%; top:-16px; width:26px; height:44px; margin-left:-13px;
    border:2px solid #c8c2b2; border-radius:4px; background:rgba(0,0,0,.12); }
  /* contadores tipo odômetro */
  .contadores { display:flex; flex-wrap:wrap; gap:10px; justify-content:center; margin-bottom:14px; }
  .contador { background:#14120f; border:2px inset #57604f; border-radius:6px; padding:6px 14px 4px;
    text-align:center; min-width:118px; }
  .contador .valor { font-family:'Courier New',monospace; font-size:27px; font-weight:bold; color:#f3e9d2; line-height:1.05; }
  .contador .rotulo { font-size:10px; letter-spacing:2px; text-transform:uppercase; color:#b9c69a; }
  /* teclas redondas */
  .teclado { display:flex; flex-direction:column; align-items:center; gap:7px; }
  .fileira { display:flex; gap:7px; }
  .fileira:nth-child(2) { margin-left:22px; } .fileira:nth-child(3) { margin-left:40px; }
  .fileira:nth-child(4) { margin-left:64px; }
  .tecla { width:46px; height:46px; border-radius:50%; display:flex; align-items:center; justify-content:center;
    font-family:'Courier New',monospace; font-size:16px; color:#f3e9d2; text-transform:uppercase;
    background:radial-gradient(circle at 38% 32%,#4c4a44,#26241f 68%);
    border:3px solid #b9b2a0; box-shadow:0 4px 0 #100e0c, 0 6px 9px rgba(0,0,0,.5);
    transition:transform .05s, background .2s; user-select:none; }
  .tecla.apertada { transform:translateY(3px); box-shadow:0 1px 0 #100e0c; background:radial-gradient(circle at 38% 32%,#7a766a,#3a382f 68%); }
  .tecla.calor0 { background:radial-gradient(circle at 38% 32%,#93a873,#5c7048 70%); }
  .tecla.calor1 { background:radial-gradient(circle at 38% 32%,#e8c877,#b98f2e 70%); color:#2b2620; }
  .tecla.calor2 { background:radial-gradient(circle at 38% 32%,#dd8a4e,#a85a24 70%); }
  .tecla.calor3 { background:radial-gradient(circle at 38% 32%,#d95f4e,#8f2718 70%); }
  .espaco { width:330px; height:34px; border-radius:17px; margin-top:3px;
    background:linear-gradient(0deg,#1c1a16,#3a382f); border:3px solid #b9b2a0;
    box-shadow:0 4px 0 #100e0c; transition:transform .05s; }
  .espaco.apertada { transform:translateY(3px); box-shadow:0 1px 0 #100e0c; }
  .espaco.calor0 { background:linear-gradient(0deg,#46583a,#6d8455); }
  .espaco.calor1,.espaco.calor2,.espaco.calor3 { background:linear-gradient(0deg,#8f2718,#c0392b); }
  .acoes { display:flex; flex-wrap:wrap; gap:10px; justify-content:center; margin-top:16px; }
  .botao { font-family:'Courier New',monospace; font-size:14px; cursor:pointer; padding:9px 18px;
    background:#efe3c2; color:#3a3222; border:1px solid #8a7a5c; border-bottom:4px solid #8a7a5c; }
  .botao:hover { background:#fff8e2; }
  .botao.principal { background:#a93226; color:#fbf6e6; border-color:#6e1f16; border-bottom-color:#6e1f16; }
  /* laudo grampeado embaixo da máquina */
  .laudo { display:none; background:#fbf6e6; margin:18px 34px 0; padding:18px 24px 20px;
    box-shadow:0 10px 24px rgba(0,0,0,.4); position:relative;
    background-image:repeating-linear-gradient(0deg,transparent 0 25px,#cdd9e2 25px 26px); background-position:0 8px; }
  .laudo::before { content:""; position:absolute; top:-9px; left:50%; width:74px; height:18px; margin-left:-37px;
    background:rgba(232,200,119,.75); border:1px solid rgba(150,120,60,.5); transform:rotate(-2deg); }
  .laudo h2 { margin:4px 0 8px; font-family:'Courier New',monospace; font-size:19px; }
  .laudo p { margin:6px 0; font-family:'Courier New',monospace; font-size:14px; line-height:26px; }
  .chip { display:inline-block; border:1.5px solid #a93226; color:#7c241a; border-radius:14px;
    padding:1px 10px; margin:2px 3px; font-family:'Courier New',monospace; font-size:13px; background:#fff8e2; }
  .barra-fileira { display:flex; align-items:center; gap:10px; font-family:'Courier New',monospace; font-size:13px; margin:3px 0; }
  .barra-fileira .nome { width:150px; text-align:right; }
  .barra-fileira .trilho { flex:1; height:13px; background:#e7dcc0; border:1px solid #c9b98f; }
  .barra-fileira .preench { height:100%; background:#3f5a4c; }
  details.proprio { margin:14px 34px 0; color:#f3e9d2; font-family:'Courier New',monospace; font-size:13px; }
  details.proprio textarea { width:100%; min-height:74px; margin-top:8px; padding:10px;
    font-family:'Courier New',monospace; font-size:15px; background:#fbf6e6; border:1px solid #8a7a5c; }
  .rodape { text-align:center; color:#e7dcc0; font-family:'Courier New',monospace; font-size:12.5px; margin-top:20px; }
  #entrada { position:absolute; opacity:0; pointer-events:none; }
  @media (max-width:760px) {
    .folha-wrap,.laudo,details.proprio { margin-left:0; margin-right:0; }
    .folha { padding:20px 16px 24px 34px; } .folha::before { left:24px; }
    #texto { font-size:18px; line-height:29px; }
    .tecla { width:32px; height:32px; font-size:12px; border-width:2px; }
    .fileira { gap:4px; } .espaco { width:210px; }
    .corpo { padding:14px 8px 20px; } .fita { margin:0 8px 10px; }
    .plaquinha { flex-direction:column; align-items:flex-start; }
  }
</style>
</head>
<body>
<div class="mesa">
  <div class="plaquinha">
    <div>
      <h1><span class="num">ARA 480</span> · Teclado</h1>
      <p>cada tecla no papel, cada erro na fita</p>
    </div>
    <div class="local">127.0.0.1:4800<br>100% local · sem nuvem</div>
  </div>

  <div class="fichas" id="fichas-textos" aria-label="Textos de treino"></div>
  <div class="fichas" id="fichas-tempo" aria-label="Tempo do teste">
    <span class="separador">tempo:</span>
  </div>

  <div class="folha-wrap">
    <div class="folha" id="folha" title="Clique e comece a digitar">
      <div class="cabecalho"><span id="titulo-texto">folha nº 1</span><span id="estado">clique na folha e digite</span></div>
      <div id="texto"></div>
      <div id="carimbo"><div class="nota" id="carimbo-nota">–</div><div class="veredito" id="carimbo-veredito"></div></div>
    </div>
    <input id="entrada" autocomplete="off" autocapitalize="off" spellcheck="false" aria-label="Área de digitação">
  </div>

  <div class="carro" id="carro">
    <div class="alavanca" id="alavanca" title="Alavanca do carro: folha nova"></div>
    <div class="rolo"></div>
    <div class="regua"></div>
  </div>

  <div class="corpo">
    <div class="marca">Teclado <b>480</b> · fita bicolor</div>
    <div class="fita">
      <div class="carretel" id="carretel-esq"></div>
      <div class="tira"></div>
      <div class="carretel" id="carretel-dir"></div>
    </div>
    <div class="contadores">
      <div class="contador"><div class="valor" id="m-tempo">60</div><div class="rotulo">segundos</div></div>
      <div class="contador"><div class="valor" id="m-wpm">0,0</div><div class="rotulo">WPM líquido</div></div>
      <div class="contador"><div class="valor" id="m-precisao">100%</div><div class="rotulo">precisão</div></div>
      <div class="contador"><div class="valor" id="m-progresso">0%</div><div class="rotulo">da folha</div></div>
    </div>
    <div class="teclado" id="teclado"></div>
    <div class="acoes">
      <button class="botao principal" id="btn-reiniciar">folha nova (mesmo texto)</button>
      <button class="botao" id="btn-proximo">próximo texto</button>
      <button class="botao" id="btn-fita">virar a fita: tinta vermelha</button>
      <button class="botao" id="btn-encerrar">encerrar e carimbar</button>
    </div>
  </div>

  <section class="laudo" id="laudo">
    <h2>Laudo da folha</h2>
    <p id="laudo-resumo"></p>
    <p><b>Teclas fracas:</b> <span id="laudo-fracas"></span></p>
    <p><b>Confusões:</b> <span id="laudo-confusoes"></span></p>
    <div id="laudo-fileiras"></div>
    <p id="laudo-dedo"></p>
  </section>

  <details class="proprio">
    <summary>digitar um texto meu (fica só nesta página)</summary>
    <textarea id="texto-proprio" placeholder="Cole aqui o texto que você quer treinar (mínimo de 20 caracteres)…"></textarea>
    <button class="botao" id="btn-proprio" style="margin-top:8px">usar este texto</button>
  </details>

  <p class="rodape">o relógio começa na primeira tecla · WPM líquido conta só os acertos (5 caracteres = 1 palavra) · nada sai desta máquina</p>
</div>

<script>
"use strict";
var RESERVA = [{id:1,titulo:"Café da manhã",nivel:"fácil",
  corpo:"Na cozinha, o café da manhã espera na mesa enquanto a chuva bate na janela e o relógio marca sete horas em ponto."}];
var textos = RESERVA, atual = 0, duracao = 60;
var alvo = "", digitado = [], inicio = null, relogio = null, encerrado = false;
var giros = 0, correcoes = 0;
var $ = function(id){ return document.getElementById(id); };
function fmt(v){ return v.toFixed(1).replace(".", ","); }
function chars(s){ return Array.from(s); }

var FILEIRAS_TECLAS = ["1234567890","qwertyuiop","asdfghjklç","zxcvbnm,."];
function montarTeclado(){
  var kb = $("teclado"); kb.innerHTML = "";
  FILEIRAS_TECLAS.forEach(function(linha){
    var f = document.createElement("div"); f.className = "fileira";
    chars(linha).forEach(function(c){
      var t = document.createElement("div"); t.className = "tecla";
      t.dataset.tecla = c; t.textContent = c; f.appendChild(t);
    });
    kb.appendChild(f);
  });
  var esp = document.createElement("div");
  esp.className = "espaco"; esp.dataset.tecla = " "; esp.title = "barra de espaço";
  kb.appendChild(esp);
}
function teclaEl(c){
  c = (c || "").toLowerCase();
  return document.querySelector('[data-tecla="' + c.replace('"','') + '"]');
}
function apertar(c){
  var el = teclaEl(c); if (!el) return;
  el.classList.add("apertada");
  setTimeout(function(){ el.classList.remove("apertada"); }, 110);
  giros += 14;
  $("carretel-esq").style.transform = "rotate(" + giros + "deg)";
  $("carretel-dir").style.transform = "rotate(" + (-giros) + "deg)";
}

function montarFichas(){
  var caixa = $("fichas-textos"); caixa.innerHTML = "";
  textos.forEach(function(t, i){
    var b = document.createElement("button");
    b.className = "ficha" + (i === atual ? " ativa" : "");
    b.textContent = t.id + " · " + t.titulo + " (" + t.nivel + ")";
    b.onclick = function(){ atual = i; preparar(t.corpo, "folha nº " + t.id + " — " + t.titulo); montarFichas(); };
    caixa.appendChild(b);
  });
  var tempos = $("fichas-tempo");
  tempos.querySelectorAll(".ficha").forEach(function(e){ e.remove(); });
  [[30,"30 s"],[60,"60 s"],[120,"120 s"],[0,"livre"]].forEach(function(par){
    var b = document.createElement("button");
    b.className = "ficha tempo" + (duracao === par[0] ? " ativa" : "");
    b.textContent = par[1];
    b.onclick = function(){ duracao = par[0]; preparar(alvo, $("titulo-texto").textContent); montarFichas(); };
    tempos.appendChild(b);
  });
}

function preparar(corpo, titulo){
  alvo = corpo; digitado = []; inicio = null; encerrado = false; correcoes = 0;
  if (relogio) { clearInterval(relogio); relogio = null; }
  $("titulo-texto").textContent = titulo;
  $("estado").textContent = "clique na folha e digite";
  $("carimbo").style.display = "none";
  $("laudo").style.display = "none";
  document.querySelectorAll(".tecla,.espaco").forEach(function(el){
    el.classList.remove("calor0","calor1","calor2","calor3"); el.removeAttribute("title");
  });
  desenhar(); atualizarContadores(0);
  $("entrada").focus();
}

function desenhar(){
  var a = chars(alvo), html = "";
  for (var i = 0; i < a.length; i++){
    var cls = "pendente";
    if (i < digitado.length) cls = digitado[i] === a[i] ? "certo" : "errado";
    else if (i === digitado.length && !encerrado) cls += " atual";
    var c = a[i] === " " ? "&nbsp;" : a[i].replace(/&/g,"&amp;").replace(/</g,"&lt;");
    html += '<span class="' + cls + '">' + c + "</span>";
  }
  for (var j = a.length; j < digitado.length; j++){
    html += '<span class="errado">' + digitado[j].replace(/&/g,"&amp;").replace(/</g,"&lt;") + "</span>";
  }
  $("texto").innerHTML = html;
  var prog = a.length ? Math.min(digitado.length, a.length) / a.length : 0;
  $("carro").style.transform = "translateX(" + (-prog * 34) + "px)";
}

function metricas(segundos){
  var a = chars(alvo), acertos = 0, erros = 0;
  for (var i = 0; i < digitado.length; i++){
    if (i < a.length && digitado[i] === a[i]) acertos++; else erros++;
  }
  var tentativas = acertos + erros;
  var min = Math.max(segundos, 0.001) / 60;
  return {
    acertos: acertos, erros: erros,
    precisao: tentativas ? acertos / tentativas * 100 : 100,
    wpm: segundos > 0 ? (acertos / 5) / min : 0,
    progresso: a.length ? Math.min(digitado.length, a.length) / a.length * 100 : 0
  };
}
function decorrido(){ return inicio ? (Date.now() - inicio) / 1000 : 0; }
function atualizarContadores(seg){
  var m = metricas(seg);
  $("m-tempo").textContent = duracao ? Math.max(0, Math.ceil(duracao - seg)) : Math.floor(seg);
  $("m-wpm").textContent = fmt(m.wpm);
  $("m-precisao").textContent = fmt(m.precisao) + "%";
  $("m-progresso").textContent = Math.round(m.progresso) + "%";
}

function comecarSePreciso(){
  if (inicio || encerrado) return;
  inicio = Date.now();
  $("estado").textContent = "datilografando…";
  relogio = setInterval(function(){
    var seg = decorrido();
    atualizarContadores(seg);
    if (duracao && seg >= duracao) encerrar();
  }, 120);
}

function encerrar(){
  if (encerrado || !inicio) return;
  encerrado = true;
  if (relogio) { clearInterval(relogio); relogio = null; }
  var seg = Math.max(decorrido(), 0.1);
  if (duracao) seg = Math.min(seg, duracao);
  atualizarContadores(seg); desenhar();
  $("estado").textContent = "folha encerrada — laudo abaixo";
  var corpo = JSON.stringify({alvo: alvo, digitado: digitado.join(""), segundos: Math.round(seg * 10) / 10});
  fetch("/api/analisar", {method:"POST", headers:{"Content-Type":"application/json"}, body:corpo})
    .then(function(r){ return r.json(); })
    .then(function(a){ mostrarLaudo(a, seg); })
    .catch(function(){ mostrarLaudo(analiseLocal(seg), seg); });
}

function analiseLocal(seg){
  var m = metricas(seg), a = chars(alvo);
  var porTecla = {}, conf = {};
  for (var i = 0; i < digitado.length; i++){
    var esp = i < a.length ? a[i] : digitado[i];
    var chave = esp.toLowerCase();
    porTecla[chave] = porTecla[chave] || {tecla:chave, acertos:0, erros:0};
    if (i < a.length && digitado[i] === a[i]) porTecla[chave].acertos++;
    else {
      porTecla[chave].erros++;
      if (i < a.length){ var k = a[i] + "→" + digitado[i]; conf[k] = (conf[k]||0)+1; }
    }
  }
  var teclas = Object.values(porTecla);
  teclas.forEach(function(t){ t.taxa_erro = t.erros/(t.acertos+t.erros)*100; });
  var fracas = teclas.filter(function(t){return t.erros>0;})
    .sort(function(x,y){return y.taxa_erro-x.taxa_erro;}).slice(0,8);
  var nota = Math.round(Math.min(m.wpm/80,1)*60 + m.precisao/100*40);
  return { wpm_bruto:(digitado.length/5)/(seg/60), wpm_liquido:m.wpm, precisao:m.precisao,
    acertos:m.acertos, substituicoes:m.erros, excedentes:Math.max(0,digitado.length-a.length),
    faltantes:Math.max(0,a.length-digitarLen()), palavras_certas:0, palavras_alvo:alvo.split(/\s+/).length,
    nota:nota, veredito: nota>=85?"fita nova, mão firme":nota>=70?"carro andando bem":nota>=50?"precisa de óleo nas teclas":"devagar, tecla por tecla",
    teclas:teclas, teclas_fracas:fracas,
    confusoes:Object.keys(conf).map(function(k){ var p=k.split("→"); return {esperado:p[0],digitado:p[1],vezes:conf[k]}; }),
    fileiras:[], dedos:[] };
  function digitarLen(){ return digitado.length; }
}

function rotulo(c){ return c === " " ? "␣" : c; }
function mostrarLaudo(a, seg){
  $("carimbo-nota").textContent = "NOTA " + a.nota;
  $("carimbo-veredito").textContent = a.veredito;
  $("carimbo").style.display = "block";
  $("laudo").style.display = "block";
  $("laudo-resumo").textContent =
    "WPM bruto " + fmt(a.wpm_bruto) + " · WPM líquido " + fmt(a.wpm_liquido) +
    " · precisão " + fmt(a.precisao) + "% em " + fmt(seg) + " s — " + a.acertos +
    " acertos, " + a.substituicoes + " substituições, " + a.excedentes +
    " excedentes, " + a.faltantes + " faltantes · palavras certas " +
    a.palavras_certas + "/" + a.palavras_alvo + " · " + correcoes + " correção(ões) com backspace.";
  $("laudo-fracas").innerHTML = a.teclas_fracas.length
    ? a.teclas_fracas.map(function(t){
        return '<span class="chip">' + rotulo(t.tecla) + " · " + t.erros + "/" +
          (t.acertos+t.erros) + " (" + fmt(t.taxa_erro) + "%)</span>";
      }).join("")
    : "nenhuma — folha limpa.";
  $("laudo-confusoes").innerHTML = a.confusoes.length
    ? a.confusoes.map(function(c){
        return '<span class="chip">' + rotulo(c.esperado) + "→" + rotulo(c.digitado) +
          " ×" + c.vezes + "</span>";
      }).join("")
    : "nenhuma.";
  $("laudo-fileiras").innerHTML = (a.fileiras || [])
    .filter(function(g){ return g.acertos + g.erros > 0; })
    .map(function(g){
      return '<div class="barra-fileira"><span class="nome">' + g.nome + '</span>' +
        '<span class="trilho"><div class="preench" style="width:' + g.precisao + '%"></div></span>' +
        "<span>" + fmt(g.precisao) + "%</span></div>";
    }).join("");
  var dedos = (a.dedos || []).filter(function(g){ return g.erros > 0; })
    .sort(function(x,y){ return x.precisao - y.precisao; });
  $("laudo-dedo").textContent = dedos.length
    ? "Dedo que mais tropeçou: " + dedos[0].nome + " (" + fmt(dedos[0].precisao) + "% de precisão)."
    : "";
  (a.teclas || []).forEach(function(t){
    var el = teclaEl(t.tecla); if (!el) return;
    var nivel = t.erros === 0 ? 0 : t.taxa_erro < 34 ? 1 : t.taxa_erro < 67 ? 2 : 3;
    el.classList.add("calor" + nivel);
    el.title = rotulo(t.tecla) + ": " + t.acertos + " acerto(s), " + t.erros + " erro(s)";
  });
  $("laudo").scrollIntoView({behavior:"smooth", block:"nearest"});
}

document.addEventListener("keydown", function(ev){
  var tag = (ev.target && ev.target.tagName) || "";
  if (tag === "TEXTAREA" || tag === "SELECT") return;
  if (encerrado) return;
  if (ev.key === "Backspace"){
    ev.preventDefault();
    if (digitado.length){ digitado.pop(); correcoes++; desenhar(); atualizarContadores(decorrido()); }
    return;
  }
  if (ev.key.length !== 1 || ev.ctrlKey || ev.metaKey || ev.altKey) return;
  ev.preventDefault();
  comecarSePreciso();
  digitado.push(ev.key);
  apertar(ev.key);
  desenhar(); atualizarContadores(decorrido());
  if (digitado.length >= chars(alvo).length) encerrar();
});
$("folha").addEventListener("click", function(){ $("entrada").focus(); });
$("btn-reiniciar").onclick = function(){ preparar(alvo, $("titulo-texto").textContent); };
$("alavanca").onclick = function(){ preparar(alvo, $("titulo-texto").textContent); };
$("btn-proximo").onclick = function(){
  atual = (atual + 1) % textos.length;
  preparar(textos[atual].corpo, "folha nº " + textos[atual].id + " — " + textos[atual].titulo);
  montarFichas();
};
$("btn-fita").onclick = function(){
  var vermelha = document.body.classList.toggle("fita-vermelha");
  this.textContent = vermelha ? "virar a fita: tinta preta" : "virar a fita: tinta vermelha";
  $("entrada").focus();
};
$("btn-encerrar").onclick = function(){ if (inicio) encerrar(); };
$("btn-proprio").onclick = function(){
  var t = $("texto-proprio").value.replace(/\s+/g, " ").trim();
  if (chars(t).length < 20){ alert("Texto curto demais: use pelo menos 20 caracteres."); return; }
  preparar(t, "folha avulsa — texto seu");
};

montarTeclado();
preparar(RESERVA[0].corpo, "folha nº 1 — Café da manhã");
montarFichas();
fetch("/api/textos").then(function(r){ return r.json(); }).then(function(d){
  if (d.textos && d.textos.length){ textos = d.textos; montarFichas(); }
}).catch(function(){ /* página aberta como arquivo: fica o texto reserva */ });
</script>
</body>
</html>
"##;
