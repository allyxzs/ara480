#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) desenhando a máquina
de escrever com os valores reais da demo do ARA 480 (lidos da saída do
binário): a folha vai sendo datilografada quadro a quadro, os erros saem
em vermelho e o carimbo da nota fecha a cena."""
import math
import pathlib
import re
import subprocess

from PIL import Image, ImageDraw, ImageFont

RAIZ = pathlib.Path(__file__).resolve().parent.parent
W, H = 820, 460

MADEIRA = (110, 79, 48)
MADEIRA_ESCURA = (92, 65, 38)
PAPEL = (251, 246, 230)
PAUTA = (185, 200, 212)
MARGEM = (217, 138, 128)
TINTA = (38, 34, 30)
CINZA = (138, 122, 92)
VERMELHO = (169, 50, 38)
VERMELHO_VIVO = (192, 57, 43)
VERDE_CORPO = (34, 56, 44)
VERDE_ESCURO = (22, 38, 29)
CREME = (243, 233, 210)
OURO = (232, 200, 119)
TECLA = (38, 36, 31)
ARO = (185, 178, 160)


def fonte(tamanho, negrito=False):
    candidatos = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for c in candidatos:
        if pathlib.Path(c).exists():
            return ImageFont.truetype(c, tamanho)
    return ImageFont.load_default()


def mono(tamanho, negrito=False):
    nome = "DejaVuSansMono-Bold.ttf" if negrito else "DejaVuSansMono.ttf"
    c = f"/usr/share/fonts/truetype/dejavu/{nome}"
    if pathlib.Path(c).exists():
        return ImageFont.truetype(c, tamanho)
    return ImageFont.load_default()


def valores_demo():
    saida = subprocess.run(
        [str(RAIZ / "bin" / "ara480"), "demo"],
        capture_output=True, text=True, check=True,
    ).stdout
    alvo = re.search(r"^Alvo:\s+(.+)$", saida, re.M).group(1)
    digitado = re.search(r"^Digitado:\s+(.+)$", saida, re.M).group(1)
    wpm = re.search(r"WPM bruto ([\d,]+) · WPM líquido ([\d,]+)", saida)
    prec = re.search(r"Precisão ([\d,]+)% — (\d+) acertos, (\d+) substituições", saida)
    nota = re.search(r"Nota: (\d+)/100 — (.+)", saida)
    fracas = re.search(r"Teclas fracas: (.+)", saida).group(1)
    return {
        "alvo": alvo,
        "digitado": digitado,
        "wpm_bruto": wpm.group(1),
        "wpm_liquido": wpm.group(2),
        "precisao": prec.group(1),
        "acertos": int(prec.group(2)),
        "erros": int(prec.group(3)),
        "nota": int(nota.group(1)),
        "veredito": nota.group(2),
        "fracas": [p.strip().split(" ")[0] for p in fracas.split("·")],
    }


FILEIRAS = ["1234567890", "qwertyuiop", "asdfghjklç", "zxcvbnm"]


def cena(v, quadro, total=12):
    img = Image.new("RGB", (W, H), MADEIRA)
    d = ImageDraw.Draw(img)
    # tábuas da mesa
    for y in range(0, H, 58):
        d.line([0, y, W, y], fill=MADEIRA_ESCURA, width=2)
    for x in range(74, W, 148):
        d.line([x, 0, x, H], fill=(100, 72, 42), width=1)

    progresso = (quadro + 1) / total
    revelados = round(len(v["digitado"]) * progresso)

    # plaquinha
    d.text((28, 20), "ARA 480", font=mono(26, True), fill=OURO)
    d.text((28, 50), "Teclado", font=fonte(27, True), fill=CREME)
    d.text((28, 84), "cada tecla no papel,", font=fonte(14), fill=OURO)
    d.text((28, 102), "cada erro na fita", font=fonte(14), fill=OURO)

    # cartão de contadores (valores finais da demo, revelados no fim)
    d.rectangle([28, 132, 188, 262], fill=PAPEL, outline=CINZA, width=2)
    d.text((42, 142), "LAUDO DA FOLHA", font=mono(12), fill=CINZA)
    linhas = [
        ("WPM líquido", v["wpm_liquido"]),
        ("WPM bruto", v["wpm_bruto"]),
        ("precisão", v["precisao"] + "%"),
        ("acertos", str(v["acertos"])),
    ]
    y = 166
    for rotulo, valor in linhas:
        d.text((42, y), rotulo, font=mono(12), fill=TINTA)
        d.text((176, y - 3), valor, font=mono(17, True), fill=VERMELHO, anchor="ra")
        y += 26

    # folha pautada (anda para a esquerda conforme o carro avança)
    fx = 238 - round(progresso * 26)
    d.rectangle([fx, 24, fx + 452, 240], fill=PAPEL, outline=(201, 185, 143), width=2)
    for i in range(6):
        ly = 66 + i * 29
        d.line([fx + 14, ly, fx + 438, ly], fill=PAUTA, width=1)
    d.line([fx + 42, 24, fx + 42, 240], fill=MARGEM, width=2)
    d.text((fx + 54, 34), "FOLHA Nº 1 — CAFÉ DA MANHÃ", font=mono(12), fill=CINZA)
    # texto datilografado, erro em vermelho
    por_linha = 36
    f = mono(16, True)
    largura_char = d.textlength("M", font=f)
    posicoes, linha, coluna = [], 0, 0
    palavras = v["digitado"].split(" ")
    idx = 0
    for pi, palavra in enumerate(palavras):
        if coluna and coluna + len(palavra) > por_linha:
            linha, coluna = linha + 1, 0
        for c in palavra:
            posicoes.append((linha, coluna)); coluna += 1; idx += 1
        if pi < len(palavras) - 1:
            posicoes.append((linha, coluna)); coluna += 1; idx += 1
    for i, c in enumerate(v["digitado"][:revelados]):
        linha, coluna = posicoes[i]
        x = fx + 54 + coluna * largura_char
        y = 48 + linha * 29
        errado = i >= len(v["alvo"]) or v["alvo"][i] != c
        d.text((x, y), c, font=f, fill=VERMELHO_VIVO if errado else TINTA)
    # cursor
    if revelados < len(v["digitado"]):
        linha, coluna = posicoes[revelados]
        x = fx + 54 + coluna * largura_char
        y = 48 + linha * 29
        d.line([x, y + 20, x + largura_char, y + 20], fill=VERMELHO, width=3)

    # carro e rolo
    d.rounded_rectangle([206, 238, 742, 264], radius=13, fill=TINTA)
    for cx in (196, 752):
        d.ellipse([cx - 20, 232, cx + 20, 272], fill=(58, 54, 47), outline=(16, 14, 12), width=3)
        d.ellipse([cx - 7, 245, cx + 7, 259], fill=(20, 18, 15))

    # corpo esmaltado
    d.rounded_rectangle([150, 272, 798, 448], radius=20, fill=VERDE_CORPO, outline=VERDE_ESCURO, width=3)
    d.text((474, 282), "T E C L A D O   4 8 0", font=fonte(15, True), fill=OURO, anchor="ma")

    # fita bicolor e carretéis girando
    d.rectangle([252, 306, 696, 315], fill=TINTA)
    d.rectangle([252, 315, 696, 324], fill=VERMELHO)
    for cx in (232, 716):
        d.ellipse([cx - 24, 291, cx + 24, 339], fill=TINTA, outline=ARO, width=3)
        for k in range(4):
            ang = math.radians(quadro * 28 + k * 90)
            d.line([cx, 315, cx + 17 * math.cos(ang), 315 + 17 * math.sin(ang)],
                   fill=ARO, width=3)
        d.ellipse([cx - 5, 310, cx + 5, 320], fill=CREME)
    d.rectangle([462, 300, 486, 330], outline=(200, 194, 178), width=3)

    # teclas redondas; a atual acende, as fracas esquentam no fim
    atual = v["digitado"][min(revelados, len(v["digitado"]) - 1)].lower()
    for r, linha in enumerate(FILEIRAS):
        y = 350 + r * 22
        x0 = 474 - (len(linha) - 1) * 15 + r * 12
        for i, tecla in enumerate(linha):
            x = x0 + i * 30
            if quadro == total - 1 and tecla in v["fracas"]:
                fill = VERMELHO_VIVO
            elif tecla == atual and quadro < total - 1:
                fill = OURO
            else:
                fill = TECLA
            d.ellipse([x - 11, y - 11, x + 11, y + 11], fill=fill, outline=ARO, width=2)
            d.text((x, y), tecla.upper(), font=mono(11, True),
                   fill=TINTA if fill == OURO else CREME, anchor="mm")
    d.rounded_rectangle([374, 430, 574, 444], radius=8, fill=TECLA, outline=ARO, width=2)

    # carimbo da nota nos últimos quadros
    if quadro >= total - 3:
        selo = Image.new("RGBA", (210, 84), (0, 0, 0, 0))
        sd = ImageDraw.Draw(selo)
        sd.rectangle([4, 4, 206, 80], outline=VERMELHO + (255,), width=4)
        sd.rectangle([10, 10, 200, 74], outline=VERMELHO + (255,), width=2)
        sd.text((105, 16), f"NOTA {v['nota']}", font=mono(30, True),
                fill=VERMELHO + (255,), anchor="ma")
        sd.text((105, 56), v["veredito"], font=mono(10), fill=VERMELHO + (255,), anchor="ma")
        selo = selo.rotate(7, expand=True, resample=Image.BICUBIC)
        img.paste(selo, (486, 122), selo)

    d.text((28, 428), "127.0.0.1:4800", font=mono(13), fill=CREME)
    d.text((28, 412), "100% local", font=mono(13), fill=OURO)
    return img


def main():
    v = valores_demo()
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    total = 12
    cena(v, total - 1, total).save(assets / "print.png")
    quadros = [cena(v, i, total) for i in range(total)]
    quadros[0].save(
        assets / "demo.gif", save_all=True, append_images=quadros[1:],
        duration=700, loop=0,
    )
    print(f"print.png e demo.gif gerados (nota {v['nota']}, "
          f"WPM líquido {v['wpm_liquido']}, precisão {v['precisao']}%)")


if __name__ == "__main__":
    main()
