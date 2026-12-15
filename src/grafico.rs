//! Gráfico SVG de receitas × despesas por mês da demo, gerado pelo
//! próprio código do agente (determinístico byte a byte).

use crate::exemplo::livro_demo;
use crate::nucleo::{analisar, fmt_brl, HOJE_DEMO};

pub fn grafico_svg() -> String {
    let livro = livro_demo();
    let resumo = analisar(&livro, HOJE_DEMO).expect("resumo da demo");
    let maior = resumo
        .meses
        .iter()
        .map(|m| m.receitas.max(m.despesas))
        .max()
        .unwrap_or(1)
        .max(1) as f64;
    let mut svg = String::new();
    svg.push_str(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"400\" \
         viewBox=\"0 0 820 400\">\n",
    );
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#f7efdb\"/>\n");
    // pauta do livro-caixa ao fundo
    for y in (84..=356).step_by(24) {
        svg.push_str(&format!(
            "<line x1=\"40\" y1=\"{y}\" x2=\"780\" y2=\"{y}\" stroke=\"#dcc9a0\" stroke-width=\"1\"/>\n"
        ));
    }
    svg.push_str(
        "<text x=\"410\" y=\"36\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"22\" fill=\"#2e2118\">ARA 512 Contabilidade Pessoal — receitas × despesas</text>\n",
    );
    svg.push_str(&format!(
        "<text x=\"410\" y=\"58\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"13\" fill=\"#7a5c33\">livro-caixa da demo (dados fictícios) · saldo {} · \
         gerado pelo próprio código</text>\n",
        fmt_brl(resumo.saldo)
    ));
    // legenda
    svg.push_str("<rect x=\"292\" y=\"68\" width=\"14\" height=\"14\" fill=\"#2e6f5e\"/>\n");
    svg.push_str(
        "<text x=\"312\" y=\"80\" font-family=\"Georgia,serif\" font-size=\"13\" \
         fill=\"#2e2118\">receitas</text>\n",
    );
    svg.push_str("<rect x=\"392\" y=\"68\" width=\"14\" height=\"14\" fill=\"#b3402e\"/>\n");
    svg.push_str(
        "<text x=\"412\" y=\"80\" font-family=\"Georgia,serif\" font-size=\"13\" \
         fill=\"#2e2118\">despesas</text>\n",
    );
    let base = 340.0f64;
    let altura_max = 216.0f64;
    let passo = 680.0 / resumo.meses.len().max(1) as f64;
    for (i, mes) in resumo.meses.iter().enumerate() {
        let centro = 70.0 + passo * i as f64 + passo / 2.0;
        for (desloc, valor, cor) in
            [(-52.0, mes.receitas, "#2e6f5e"), (6.0, mes.despesas, "#b3402e")]
        {
            let altura = altura_max * valor as f64 / maior;
            svg.push_str(&format!(
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"46\" height=\"{altura:.1}\" fill=\"{cor}\"/>\n",
                centro + desloc,
                base - altura
            ));
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" \
                 font-family=\"Georgia,serif\" font-size=\"11\" fill=\"#2e2118\">{}</text>\n",
                centro + desloc + 23.0,
                base - altura - 6.0,
                fmt_brl(valor)
            ));
        }
        svg.push_str(&format!(
            "<text x=\"{centro:.1}\" y=\"{:.1}\" text-anchor=\"middle\" \
             font-family=\"Georgia,serif\" font-size=\"15\" font-weight=\"bold\" \
             fill=\"#2e2118\">{}</text>\n",
            base + 22.0,
            mes.rotulo
        ));
        svg.push_str(&format!(
            "<text x=\"{centro:.1}\" y=\"{:.1}\" text-anchor=\"middle\" \
             font-family=\"Georgia,serif\" font-size=\"12\" fill=\"#2e6f5e\">saldo {}</text>\n",
            base + 42.0,
            fmt_brl(mes.saldo)
        ));
    }
    svg.push_str(&format!(
        "<line x1=\"40\" y1=\"{base}\" x2=\"780\" y2=\"{base}\" stroke=\"#2e2118\" stroke-width=\"2\"/>\n"
    ));
    svg.push_str("</svg>\n");
    svg
}
