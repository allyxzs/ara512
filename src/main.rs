//! CLI do ARA 512 Contabilidade Pessoal: demo, resumo, grafico, serve.

use std::process::ExitCode;

use ara512::exemplo::demo_json;
use ara512::grafico::grafico_svg;
use ara512::json;
use ara512::nucleo::{analisar, fmt_brl, fmt_pct, livro_do_json, VERSAO};
use ara512::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 512 · Contabilidade Pessoal — o livro-caixa do autônomo, sem sair da sua máquina
Receitas, despesas, notas emitidas e impostos a vencer que VOCÊ informa,
organizados com resumo mensal e alertas de vencimento.

Uso:
  ara512 demo                    demonstração determinística offline (JSON)
  ara512 resumo <arquivo.json> [--hoje AAAA-MM-DD]
                                 resumo do livro-caixa do arquivo
  ara512 grafico [caminho]       gera o SVG receitas × despesas (padrão: assets/grafico.svg)
  ara512 serve [porta]           livro-caixa em http://127.0.0.1:5120/
  ara512 --version | --help

Exemplo:
  ara512 resumo exemplo/contabilidade.json --hoje 2026-12-15

Ressalva honesta: este agente organiza o que você informa. Ele NÃO
substitui um contador e NÃO calcula imposto devido por regra fiscal —
valores e vencimentos de impostos são os que você digita no arquivo.
Nada sai da sua máquina: o servidor escuta só em 127.0.0.1.
Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {msg}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match comando {
        "demo" => {
            println!("{}", demo_json());
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("ara512 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não gravei {caminho}: {e}")),
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .map(|s| s.parse().unwrap_or(PORTA_PADRAO))
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e),
            }
        }
        "resumo" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara512 resumo <arquivo.json> [--hoje AAAA-MM-DD]");
            };
            let texto = match std::fs::read_to_string(caminho) {
                Ok(t) => t,
                Err(e) => return erro(&format!("não li {caminho}: {e}")),
            };
            let livro = match json::analisar(&texto).and_then(|v| livro_do_json(&v)) {
                Ok(l) => l,
                Err(e) => return erro(&e),
            };
            let hoje = args
                .windows(2)
                .find(|j| j[0] == "--hoje")
                .map(|j| j[1].as_str())
                .unwrap_or(&livro.referencia);
            let r = match analisar(&livro, hoje) {
                Ok(r) => r,
                Err(e) => return erro(&e),
            };
            println!("Livro-caixa de {} (referência {hoje})", livro.autonomo);
            println!("\nResumo mensal");
            for m in &r.meses {
                println!(
                    "  {}  receitas {:>12} · despesas {:>12} · saldo {:>12} (margem {}%)",
                    m.rotulo,
                    fmt_brl(m.receitas),
                    fmt_brl(m.despesas),
                    fmt_brl(m.saldo),
                    fmt_pct(m.margem_pct)
                );
            }
            println!(
                "  TOTAL  receitas {:>12} · despesas {:>12} · saldo {:>12} (margem {}%)",
                fmt_brl(r.receitas),
                fmt_brl(r.despesas),
                fmt_brl(r.saldo),
                fmt_pct(r.margem_pct)
            );
            println!("\nDespesas por categoria");
            for (categoria, centavos) in &r.categorias_despesa {
                println!("  {categoria}: {}", fmt_brl(*centavos));
            }
            println!(
                "\nNotas: {} emitidas ({}) · {} pagas ({}) · {} a receber ({}) · {} cancelada(s)",
                r.notas_emitidas,
                fmt_brl(r.notas_valor),
                r.notas_pagas,
                fmt_brl(r.notas_pagas_valor),
                r.notas_a_receber,
                fmt_brl(r.notas_a_receber_valor),
                r.notas_canceladas
            );
            println!("\nImpostos informados por você (o agente não calcula imposto devido)");
            for i in &r.impostos {
                println!(
                    "  {} · competência {} · vence {} · {} · {}",
                    i.nome,
                    i.competencia,
                    i.vencimento,
                    fmt_brl(i.centavos),
                    i.situacao
                );
            }
            println!(
                "  a pagar: {} (vencidos: {} · próximos 30 dias: {}) · já pagos: {}",
                fmt_brl(r.impostos_a_vencer),
                fmt_brl(r.impostos_vencidos),
                fmt_brl(r.impostos_proximos_30d),
                fmt_brl(r.impostos_pagos)
            );
            if !r.alertas.is_empty() {
                println!("\nAlertas");
                for a in &r.alertas {
                    println!("  ⚠ {a}");
                }
            }
            println!(
                "\nRessalva: organização do que você informou — não substitui contador \
                 nem calcula imposto devido por regra fiscal."
            );
            ExitCode::SUCCESS
        }
        outro => erro(&format!("comando desconhecido: {outro} (tente --help)")),
    }
}
