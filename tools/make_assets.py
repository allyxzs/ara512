#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) da saída real da demo:
o livro-caixa de capa dura com os lançamentos e a calculadora ao lado."""
import json
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
MADEIRA, CAPA, CAPA_ESC, OURO, PAPEL, PAUTA, TINTA = (
    (93, 65, 40), (31, 70, 54), (23, 53, 40), (201, 168, 76),
    (251, 244, 223), (220, 201, 160), (46, 33, 24))
VERDE, VERMELHO, BEGE, VISOR = (46, 111, 94), (179, 64, 46), (232, 224, 204), (207, 224, 195)


def fonte(tamanho, negrito=False):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
                    if negrito else
                    "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def sem_rs(fmt):
    return fmt.replace("R$ ", "")


def cena(demo, progresso=1.0, carimbo=False):
    """progresso revela os lançamentos linha a linha e soma no visor."""
    im = Image.new("RGB", (W, H), MADEIRA)
    d = ImageDraw.Draw(im)
    for x in range(0, W, 118):  # tábuas da mesa
        d.line([x, 0, x - 30, H], fill=(84, 58, 35), width=3)
    d.text((W // 2, 30), "ARA 512 — Contabilidade Pessoal",
           font=fonte(29, True), fill=(243, 229, 195), anchor="mm")
    d.text((W // 2, 57), "o livro-caixa do autônomo: notas, impostos e organização fiscal",
           font=fonte(14), fill=(227, 211, 172), anchor="mm")

    # ---- livro de capa dura
    d.rounded_rectangle([36, 78, 596, 404], 12, fill=CAPA, outline=OURO, width=3)
    for y in range(96, 400, 52):  # nervuras da lombada
        d.line([48, y, 58, y], fill=OURO, width=4)
    d.text((316, 94), "LIVRO-CAIXA · CAPA DURA", font=fonte(13, True),
           fill=(232, 207, 143), anchor="mm")
    # página esquerda: lançamentos
    d.rectangle([66, 108, 330, 390], fill=PAPEL)
    # página direita: resumo + impostos
    d.rectangle([334, 108, 582, 390], fill=PAPEL)
    for x0, x1 in ((66, 330), (334, 582)):
        for y in range(140, 390, 22):
            d.line([x0 + 6, y, x1 - 6, y], fill=PAUTA, width=1)
    d.line([332, 108, 332, 390], fill=(190, 168, 120), width=3)  # vinco

    livro, resumo = demo["livro"], demo["resumo"]
    d.text((198, 122), "LANÇAMENTOS", font=fonte(13, True), fill=TINTA, anchor="mm")
    d.line([72, 132, 324, 132], fill=VERMELHO, width=2)
    for x in (108, 222, 268):  # colunas crédito/débito/saldo
        d.line([x, 108, x, 390], fill=(230, 190, 170), width=1)
    lancamentos = livro["lancamentos"][-11:]  # última página do livro
    visiveis = max(1, round(len(lancamentos) * progresso))
    y = 148
    for l in lancamentos[:visiveis]:
        d.text((74, y), f"{l['data'][8:10]}/{l['data'][5:7]}",
               font=fonte(11), fill=(109, 79, 34), anchor="lm")
        descricao = l["descricao"].split("—")[0].strip()
        if len(descricao) > 13:
            descricao = descricao[:12] + "…"
        d.text((112, y), descricao, font=fonte(11), fill=TINTA, anchor="lm")
        if l["tipo"] == "receita":
            d.text((264, y), sem_rs(l["valor_fmt"]), font=fonte(11, True),
                   fill=VERDE, anchor="rm")
        else:
            d.text((324, y), sem_rs(l["valor_fmt"]), font=fonte(11, True),
                   fill=VERMELHO, anchor="rm")
        y += 22

    # página direita
    d.text((458, 122), "RESUMO MENSAL", font=fonte(13, True), fill=TINTA, anchor="mm")
    d.line([340, 132, 576, 132], fill=VERMELHO, width=2)
    y = 146
    for m in resumo["meses"]:
        d.text((346, y), m["rotulo"], font=fonte(12, True), fill=TINTA, anchor="lm")
        d.text((470, y), sem_rs(m["receitas_fmt"]), font=fonte(11), fill=VERDE, anchor="rm")
        d.text((576, y), sem_rs(m["saldo_fmt"]), font=fonte(12, True), fill=TINTA, anchor="rm")
        y += 20
    d.text((458, y + 6), f"saldo {resumo['saldo_fmt']}",
           font=fonte(18, True), fill=CAPA, anchor="mm")
    y += 32
    d.text((458, y), "IMPOSTOS A VENCER", font=fonte(12, True), fill=TINTA, anchor="mm")
    y += 20
    selos = {"pago": ("PAGO", VERDE), "vencido": ("VENCIDO", VERMELHO),
             "vence hoje": ("HOJE", VERMELHO), "a vencer": ("A VENCER", (168, 106, 18))}
    for imp in resumo["impostos"]:
        nome = imp["nome"].split(" (")[0].replace(" mensal", "")
        d.text((346, y), f"{nome} {imp['rotulo']}", font=fonte(11), fill=TINTA, anchor="lm")
        d.text((500, y), sem_rs(imp["fmt"]), font=fonte(11), fill=TINTA, anchor="rm")
        rotulo, cor = selos[imp["situacao"]]
        d.rectangle([506, y - 8, 576, y + 8], outline=cor, width=2)
        d.text((541, y), rotulo, font=fonte(9, True), fill=cor, anchor="mm")
        y += 19
    if carimbo:
        d.rectangle([388, 346, 568, 378], outline=VERDE, width=4)
        d.text((478, 362), "ORGANIZADO ✓", font=fonte(17, True), fill=VERDE, anchor="mm")

    # ---- calculadora de mesa
    d.rounded_rectangle([618, 96, 786, 392], 16, fill=BEGE,
                        outline=(169, 154, 118), width=3)
    d.text((702, 118), "CALCULADORA · 512", font=fonte(12, True),
           fill=(109, 92, 58), anchor="mm")
    d.rounded_rectangle([634, 132, 770, 176], 5, fill=VISOR, outline=(138, 154, 122), width=3)
    saldo = resumo["saldo_centavos"] * progresso / 100
    texto_visor = f"{saldo:,.2f}".replace(",", "X").replace(".", ",").replace("X", ".")
    d.text((762, 154), texto_visor, font=fonte(21, True), fill=(34, 48, 28), anchor="rm")
    teclas = ["7", "8", "9", "÷", "4", "5", "6", "×", "1", "2", "3", "−",
              "0", ",", "%", "+"]
    for i, t in enumerate(teclas):
        x = 634 + (i % 4) * 35
        yy = 190 + (i // 4) * 40
        cor = (243, 226, 184) if t in "÷×−+" else (253, 250, 240)
        d.rounded_rectangle([x, yy, x + 30, yy + 33], 6, fill=cor,
                            outline=(138, 124, 92), width=2)
        d.text((x + 15, yy + 17), t, font=fonte(16, True), fill=TINTA, anchor="mm")
    d.rounded_rectangle([634, 350, 699, 383], 6, fill=VERMELHO, outline=(126, 43, 30), width=2)
    d.text((666, 367), "C", font=fonte(16, True), fill=(255, 255, 255), anchor="mm")
    d.rounded_rectangle([704, 350, 770, 383], 6, fill=VERDE, outline=(31, 77, 64), width=2)
    d.text((737, 367), "=", font=fonte(18, True), fill=(255, 255, 255), anchor="mm")

    d.text((W // 2, 424),
           f"notas a receber {resumo['notas']['a_receber_fmt']} · "
           f"impostos a pagar {resumo['impostos_a_vencer_fmt']}",
           font=fonte(15, True), fill=(243, 229, 195), anchor="mm")
    d.text((W // 2, 446),
           "organiza o que você informa — não substitui contador · 100% local",
           font=fonte(12), fill=(216, 198, 156), anchor="mm")
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin/ara512"), "demo"],
                           capture_output=True, text=True, check=True)
    demo = json.loads(saida.stdout)
    cena(demo, 1.0, carimbo=True).save(os.path.join(raiz, "assets/print.png"))
    quadros = ([cena(demo, p / 7) for p in range(1, 8)]
               + [cena(demo, 1.0)] * 2
               + [cena(demo, 1.0, carimbo=True)] * 3)
    quadros[0].save(os.path.join(raiz, "assets/demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print(f"print.png e demo.gif gerados ({len(quadros)} quadros)")


if __name__ == "__main__":
    main()
