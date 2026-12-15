//! Núcleo do ARA 512 Contabilidade Pessoal: livro-caixa do autônomo.
//!
//! Organiza o que o usuário informa — receitas, despesas, notas
//! emitidas e impostos a vencer (nome, competência, vencimento e
//! valor digitados por ele). NÃO calcula imposto devido por regra
//! fiscal e NÃO substitui um contador.
//!
//! Dinheiro é guardado em centavos inteiros: nada de erro de ponto
//! flutuante em soma de livro-caixa.

use std::collections::BTreeMap;

use crate::json::{escapar, Valor};

pub const VERSAO: &str = "1.0.0";
pub const HOJE_DEMO: &str = "2026-12-15";

// ------------------------------------------------------------------ datas

fn bissexto(ano: i64) -> bool {
    (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0
}

/// Valida "AAAA-MM-DD" de verdade (mês, dia do mês, ano bissexto).
pub fn validar_data(s: &str) -> Result<(i64, u32, u32), String> {
    let partes: Vec<&str> = s.split('-').collect();
    if partes.len() != 3 || partes[0].len() != 4 {
        return Err(format!("data inválida: {s:?} (esperado AAAA-MM-DD)"));
    }
    let ano: i64 = partes[0].parse().map_err(|_| format!("data inválida: {s:?}"))?;
    let mes: u32 = partes[1].parse().map_err(|_| format!("data inválida: {s:?}"))?;
    let dia: u32 = partes[2].parse().map_err(|_| format!("data inválida: {s:?}"))?;
    let dias_no_mes = match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if bissexto(ano) {
                29
            } else {
                28
            }
        }
        _ => return Err(format!("mês inválido em {s:?}")),
    };
    if dia == 0 || dia > dias_no_mes {
        return Err(format!("dia inválido em {s:?}"));
    }
    Ok((ano, mes, dia))
}

/// Dias desde 1970-01-01 (algoritmo civil de Howard Hinnant).
pub fn dias_desde_epoch(s: &str) -> Result<i64, String> {
    let (ano, mes, dia) = validar_data(s)?;
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = ((mes + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + dia as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146097 + doe - 719468)
}

const MESES: [&str; 12] = [
    "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
];

/// "2026-12" -> "dez/2026".
pub fn rotulo_mes(competencia: &str) -> String {
    let mut p = competencia.split('-');
    match (p.next(), p.next().and_then(|m| m.parse::<usize>().ok())) {
        (Some(ano), Some(mes)) if (1..=12).contains(&mes) => format!("{}/{ano}", MESES[mes - 1]),
        _ => competencia.to_string(),
    }
}

// ---------------------------------------------------------------- dinheiro

/// Formata centavos como moeda brasileira: 123456 -> "R$ 1.234,56".
pub fn fmt_brl(centavos: i64) -> String {
    let sinal = if centavos < 0 { "-" } else { "" };
    let abs = centavos.unsigned_abs();
    let reais = abs / 100;
    let cent = abs % 100;
    let digitos = reais.to_string();
    let mut agrupado = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(c);
    }
    format!("{sinal}R$ {agrupado},{cent:02}")
}

fn arred1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

pub fn fmt_pct(x: f64) -> String {
    format!("{:.1}", x).replace('.', ",")
}

// ------------------------------------------------------------------- tipos

#[derive(Debug, Clone, PartialEq)]
pub struct Lancamento {
    pub data: String,
    pub tipo: String, // "receita" | "despesa"
    pub descricao: String,
    pub categoria: String,
    pub centavos: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Nota {
    pub numero: String,
    pub data: String,
    pub cliente: String,
    pub centavos: i64,
    pub status: String, // "emitida" | "paga" | "cancelada"
}

#[derive(Debug, Clone, PartialEq)]
pub struct Imposto {
    pub nome: String,
    pub competencia: String,
    pub vencimento: String,
    pub centavos: i64,
    pub pago: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Livro {
    pub autonomo: String,
    pub referencia: String,
    pub lancamentos: Vec<Lancamento>,
    pub notas: Vec<Nota>,
    pub impostos: Vec<Imposto>,
}

// ----------------------------------------------------------------- leitura

fn texto_obrigatorio(v: &Valor, chave: &str, contexto: &str) -> Result<String, String> {
    v.get(chave)
        .and_then(|x| x.texto())
        .map(str::to_string)
        .ok_or_else(|| format!("{contexto}: falta o campo de texto \"{chave}\""))
}

/// Aceita "valor" em reais (4500.0) ou "valor_centavos" inteiro —
/// o segundo é o que a própria API devolve, para a página poder
/// reenviar o livro sem perder um centavo.
fn centavos_de(v: &Valor, contexto: &str) -> Result<i64, String> {
    if let Some(c) = v.get("valor_centavos").and_then(|x| x.numero()) {
        if c <= 0.0 || c.fract() != 0.0 {
            return Err(format!("{contexto}: valor_centavos precisa ser inteiro positivo"));
        }
        return Ok(c as i64);
    }
    let reais = v
        .get("valor")
        .and_then(|x| x.numero())
        .ok_or_else(|| format!("{contexto}: falta o campo numérico \"valor\""))?;
    if !reais.is_finite() || reais <= 0.0 {
        return Err(format!("{contexto}: valor precisa ser positivo"));
    }
    Ok((reais * 100.0).round() as i64)
}

pub fn livro_do_json(v: &Valor) -> Result<Livro, String> {
    let autonomo = v
        .get("autonomo")
        .and_then(|x| x.texto())
        .unwrap_or("autônomo(a)")
        .to_string();
    let referencia = v
        .get("referencia")
        .and_then(|x| x.texto())
        .unwrap_or(HOJE_DEMO)
        .to_string();
    validar_data(&referencia)?;

    let mut lancamentos = Vec::new();
    for (i, item) in v
        .get("lancamentos")
        .and_then(|x| x.lista())
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        let ctx = format!("lancamentos[{i}]");
        let data = texto_obrigatorio(item, "data", &ctx)?;
        validar_data(&data).map_err(|e| format!("{ctx}: {e}"))?;
        let tipo = texto_obrigatorio(item, "tipo", &ctx)?;
        if tipo != "receita" && tipo != "despesa" {
            return Err(format!(
                "{ctx}: tipo {tipo:?} desconhecido (use \"receita\" ou \"despesa\")"
            ));
        }
        lancamentos.push(Lancamento {
            data,
            tipo,
            descricao: texto_obrigatorio(item, "descricao", &ctx)?,
            categoria: item
                .get("categoria")
                .and_then(|x| x.texto())
                .unwrap_or("sem categoria")
                .to_string(),
            centavos: centavos_de(item, &ctx)?,
        });
    }
    lancamentos.sort_by(|a, b| a.data.cmp(&b.data).then(a.descricao.cmp(&b.descricao)));

    let mut notas = Vec::new();
    for (i, item) in v.get("notas").and_then(|x| x.lista()).unwrap_or(&[]).iter().enumerate() {
        let ctx = format!("notas[{i}]");
        let data = texto_obrigatorio(item, "data", &ctx)?;
        validar_data(&data).map_err(|e| format!("{ctx}: {e}"))?;
        let status = texto_obrigatorio(item, "status", &ctx)?;
        if !["emitida", "paga", "cancelada"].contains(&status.as_str()) {
            return Err(format!(
                "{ctx}: status {status:?} desconhecido (use emitida, paga ou cancelada)"
            ));
        }
        notas.push(Nota {
            numero: texto_obrigatorio(item, "numero", &ctx)?,
            data,
            cliente: texto_obrigatorio(item, "cliente", &ctx)?,
            centavos: centavos_de(item, &ctx)?,
            status,
        });
    }
    notas.sort_by(|a, b| a.data.cmp(&b.data).then(a.numero.cmp(&b.numero)));

    let mut impostos = Vec::new();
    for (i, item) in v
        .get("impostos")
        .and_then(|x| x.lista())
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        let ctx = format!("impostos[{i}]");
        let vencimento = texto_obrigatorio(item, "vencimento", &ctx)?;
        validar_data(&vencimento).map_err(|e| format!("{ctx}: {e}"))?;
        let competencia = texto_obrigatorio(item, "competencia", &ctx)?;
        if competencia.len() != 7 || validar_data(&format!("{competencia}-01")).is_err() {
            return Err(format!("{ctx}: competencia {competencia:?} inválida (AAAA-MM)"));
        }
        impostos.push(Imposto {
            nome: texto_obrigatorio(item, "nome", &ctx)?,
            competencia,
            vencimento,
            centavos: centavos_de(item, &ctx)?,
            pago: item.get("pago").and_then(|x| x.booleano()).unwrap_or(false),
        });
    }
    impostos.sort_by(|a, b| a.vencimento.cmp(&b.vencimento).then(a.nome.cmp(&b.nome)));

    Ok(Livro { autonomo, referencia, lancamentos, notas, impostos })
}

// ------------------------------------------------------------------ resumo

#[derive(Debug, Clone, PartialEq)]
pub struct Mes {
    pub competencia: String,
    pub rotulo: String,
    pub receitas: i64,
    pub despesas: i64,
    pub saldo: i64,
    pub margem_pct: f64, // saldo / receitas
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImpostoResumo {
    pub nome: String,
    pub competencia: String,
    pub vencimento: String,
    pub centavos: i64,
    pub pago: bool,
    pub situacao: String, // "pago" | "vencido" | "vence hoje" | "a vencer"
    pub dias: i64,        // dias até o vencimento (negativo = atrasado)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resumo {
    pub hoje: String,
    pub meses: Vec<Mes>,
    pub receitas: i64,
    pub despesas: i64,
    pub saldo: i64,
    pub margem_pct: f64,
    pub categorias_receita: Vec<(String, i64)>,
    pub categorias_despesa: Vec<(String, i64)>,
    pub notas_emitidas: usize, // válidas: emitidas + pagas
    pub notas_valor: i64,
    pub notas_pagas: usize,
    pub notas_pagas_valor: i64,
    pub notas_a_receber: usize,
    pub notas_a_receber_valor: i64,
    pub notas_canceladas: usize,
    pub impostos: Vec<ImpostoResumo>,
    pub impostos_a_vencer: i64, // tudo que falta pagar
    pub impostos_vencidos: i64,
    pub impostos_proximos_30d: i64, // não pagos com vencimento até hoje+30
    pub impostos_pagos: i64,
    pub alertas: Vec<String>,
}

fn categorias(livro: &Livro, tipo: &str) -> Vec<(String, i64)> {
    let mut mapa: BTreeMap<&str, i64> = BTreeMap::new();
    for l in livro.lancamentos.iter().filter(|l| l.tipo == tipo) {
        *mapa.entry(&l.categoria).or_insert(0) += l.centavos;
    }
    let mut lista: Vec<(String, i64)> =
        mapa.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    lista.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    lista
}

pub fn analisar(livro: &Livro, hoje: &str) -> Result<Resumo, String> {
    let hoje_dias = dias_desde_epoch(hoje)?;

    let mut por_mes: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let (mut receitas, mut despesas) = (0i64, 0i64);
    for l in &livro.lancamentos {
        let entrada = por_mes.entry(l.data[..7].to_string()).or_insert((0, 0));
        if l.tipo == "receita" {
            entrada.0 += l.centavos;
            receitas += l.centavos;
        } else {
            entrada.1 += l.centavos;
            despesas += l.centavos;
        }
    }
    let meses: Vec<Mes> = por_mes
        .into_iter()
        .map(|(competencia, (r, d))| Mes {
            rotulo: rotulo_mes(&competencia),
            margem_pct: if r > 0 { arred1(100.0 * (r - d) as f64 / r as f64) } else { 0.0 },
            competencia,
            receitas: r,
            despesas: d,
            saldo: r - d,
        })
        .collect();
    let saldo = receitas - despesas;

    let validas: Vec<&Nota> = livro.notas.iter().filter(|n| n.status != "cancelada").collect();
    let pagas: Vec<&Nota> = livro.notas.iter().filter(|n| n.status == "paga").collect();
    let a_receber: Vec<&Nota> = livro.notas.iter().filter(|n| n.status == "emitida").collect();

    let mut impostos = Vec::new();
    let (mut a_vencer, mut vencidos, mut proximos, mut pagos) = (0i64, 0i64, 0i64, 0i64);
    let mut alertas = Vec::new();
    for imp in &livro.impostos {
        let dias = dias_desde_epoch(&imp.vencimento)? - hoje_dias;
        let situacao = if imp.pago {
            pagos += imp.centavos;
            "pago"
        } else {
            a_vencer += imp.centavos;
            if dias <= 30 {
                proximos += imp.centavos;
            }
            if dias < 0 {
                vencidos += imp.centavos;
                alertas.push(format!(
                    "imposto vencido há {} dia(s): {} ({}) — {}",
                    -dias,
                    imp.nome,
                    rotulo_mes(&imp.competencia),
                    fmt_brl(imp.centavos)
                ));
                "vencido"
            } else if dias == 0 {
                alertas.push(format!(
                    "imposto vence hoje: {} ({}) — {}",
                    imp.nome,
                    rotulo_mes(&imp.competencia),
                    fmt_brl(imp.centavos)
                ));
                "vence hoje"
            } else {
                if dias <= 7 {
                    alertas.push(format!(
                        "imposto vence em {dias} dia(s): {} ({}) — {}",
                        imp.nome,
                        rotulo_mes(&imp.competencia),
                        fmt_brl(imp.centavos)
                    ));
                }
                "a vencer"
            }
        };
        impostos.push(ImpostoResumo {
            nome: imp.nome.clone(),
            competencia: imp.competencia.clone(),
            vencimento: imp.vencimento.clone(),
            centavos: imp.centavos,
            pago: imp.pago,
            situacao: situacao.to_string(),
            dias,
        });
    }

    for nota in &a_receber {
        let idade = hoje_dias - dias_desde_epoch(&nota.data)?;
        if idade > 20 {
            alertas.push(format!(
                "nota {} ({}) a receber há {idade} dias — {}",
                nota.numero,
                nota.cliente,
                fmt_brl(nota.centavos)
            ));
        }
    }
    for mes in &meses {
        if mes.saldo < 0 {
            alertas.push(format!(
                "mês no vermelho: {} fechou em {}",
                mes.rotulo,
                fmt_brl(mes.saldo)
            ));
        }
    }

    Ok(Resumo {
        hoje: hoje.to_string(),
        meses,
        receitas,
        despesas,
        saldo,
        margem_pct: if receitas > 0 {
            arred1(100.0 * saldo as f64 / receitas as f64)
        } else {
            0.0
        },
        categorias_receita: categorias(livro, "receita"),
        categorias_despesa: categorias(livro, "despesa"),
        notas_emitidas: validas.len(),
        notas_valor: validas.iter().map(|n| n.centavos).sum(),
        notas_pagas: pagas.len(),
        notas_pagas_valor: pagas.iter().map(|n| n.centavos).sum(),
        notas_a_receber: a_receber.len(),
        notas_a_receber_valor: a_receber.iter().map(|n| n.centavos).sum(),
        notas_canceladas: livro.notas.len() - validas.len(),
        impostos,
        impostos_a_vencer: a_vencer,
        impostos_vencidos: vencidos,
        impostos_proximos_30d: proximos,
        impostos_pagos: pagos,
        alertas,
    })
}

// -------------------------------------------------------------------- JSON

impl Livro {
    /// O livro como JSON reenviável (valor_centavos) + saldo acumulado
    /// após cada lançamento, para a página desenhar a coluna de saldo.
    pub fn json(&self) -> String {
        let mut acumulado = 0i64;
        let lancamentos: Vec<String> = self
            .lancamentos
            .iter()
            .map(|l| {
                acumulado += if l.tipo == "receita" { l.centavos } else { -l.centavos };
                format!(
                    "{{\"data\":{},\"tipo\":{},\"descricao\":{},\"categoria\":{},\
                     \"valor_centavos\":{},\"valor_fmt\":{},\"saldo_apos_centavos\":{},\
                     \"saldo_apos_fmt\":{}}}",
                    escapar(&l.data),
                    escapar(&l.tipo),
                    escapar(&l.descricao),
                    escapar(&l.categoria),
                    l.centavos,
                    escapar(&fmt_brl(l.centavos)),
                    acumulado,
                    escapar(&fmt_brl(acumulado)),
                )
            })
            .collect();
        let notas: Vec<String> = self
            .notas
            .iter()
            .map(|n| {
                format!(
                    "{{\"numero\":{},\"data\":{},\"cliente\":{},\"valor_centavos\":{},\
                     \"valor_fmt\":{},\"status\":{}}}",
                    escapar(&n.numero),
                    escapar(&n.data),
                    escapar(&n.cliente),
                    n.centavos,
                    escapar(&fmt_brl(n.centavos)),
                    escapar(&n.status),
                )
            })
            .collect();
        let impostos: Vec<String> = self
            .impostos
            .iter()
            .map(|i| {
                format!(
                    "{{\"nome\":{},\"competencia\":{},\"vencimento\":{},\
                     \"valor_centavos\":{},\"valor_fmt\":{},\"pago\":{}}}",
                    escapar(&i.nome),
                    escapar(&i.competencia),
                    escapar(&i.vencimento),
                    i.centavos,
                    escapar(&fmt_brl(i.centavos)),
                    i.pago,
                )
            })
            .collect();
        format!(
            "{{\"autonomo\":{},\"referencia\":{},\"lancamentos\":[{}],\"notas\":[{}],\
             \"impostos\":[{}]}}",
            escapar(&self.autonomo),
            escapar(&self.referencia),
            lancamentos.join(","),
            notas.join(","),
            impostos.join(","),
        )
    }
}

fn categorias_json(lista: &[(String, i64)]) -> String {
    let itens: Vec<String> = lista
        .iter()
        .map(|(nome, centavos)| {
            format!(
                "{{\"categoria\":{},\"centavos\":{},\"fmt\":{}}}",
                escapar(nome),
                centavos,
                escapar(&fmt_brl(*centavos))
            )
        })
        .collect();
    format!("[{}]", itens.join(","))
}

impl Resumo {
    pub fn json(&self) -> String {
        let meses: Vec<String> = self
            .meses
            .iter()
            .map(|m| {
                format!(
                    "{{\"competencia\":{},\"rotulo\":{},\"receitas_centavos\":{},\
                     \"receitas_fmt\":{},\"despesas_centavos\":{},\"despesas_fmt\":{},\
                     \"saldo_centavos\":{},\"saldo_fmt\":{},\"margem_pct\":{:.1}}}",
                    escapar(&m.competencia),
                    escapar(&m.rotulo),
                    m.receitas,
                    escapar(&fmt_brl(m.receitas)),
                    m.despesas,
                    escapar(&fmt_brl(m.despesas)),
                    m.saldo,
                    escapar(&fmt_brl(m.saldo)),
                    m.margem_pct,
                )
            })
            .collect();
        let impostos: Vec<String> = self
            .impostos
            .iter()
            .map(|i| {
                format!(
                    "{{\"nome\":{},\"competencia\":{},\"rotulo\":{},\"vencimento\":{},\
                     \"centavos\":{},\"fmt\":{},\"pago\":{},\"situacao\":{},\"dias\":{}}}",
                    escapar(&i.nome),
                    escapar(&i.competencia),
                    escapar(&rotulo_mes(&i.competencia)),
                    escapar(&i.vencimento),
                    i.centavos,
                    escapar(&fmt_brl(i.centavos)),
                    i.pago,
                    escapar(&i.situacao),
                    i.dias,
                )
            })
            .collect();
        let alertas: Vec<String> = self.alertas.iter().map(|a| escapar(a)).collect();
        format!(
            "{{\"hoje\":{},\"meses\":[{}],\"receitas_centavos\":{},\"receitas_fmt\":{},\
             \"despesas_centavos\":{},\"despesas_fmt\":{},\"saldo_centavos\":{},\
             \"saldo_fmt\":{},\"margem_pct\":{:.1},\"categorias_receita\":{},\
             \"categorias_despesa\":{},\"notas\":{{\"emitidas\":{},\"valor_centavos\":{},\
             \"valor_fmt\":{},\"pagas\":{},\"pagas_centavos\":{},\"pagas_fmt\":{},\
             \"a_receber\":{},\"a_receber_centavos\":{},\"a_receber_fmt\":{},\
             \"canceladas\":{}}},\"impostos\":[{}],\"impostos_a_vencer_centavos\":{},\
             \"impostos_a_vencer_fmt\":{},\"impostos_vencidos_centavos\":{},\
             \"impostos_vencidos_fmt\":{},\"impostos_proximos_30d_centavos\":{},\
             \"impostos_proximos_30d_fmt\":{},\"impostos_pagos_centavos\":{},\
             \"impostos_pagos_fmt\":{},\"alertas\":[{}]}}",
            escapar(&self.hoje),
            meses.join(","),
            self.receitas,
            escapar(&fmt_brl(self.receitas)),
            self.despesas,
            escapar(&fmt_brl(self.despesas)),
            self.saldo,
            escapar(&fmt_brl(self.saldo)),
            self.margem_pct,
            categorias_json(&self.categorias_receita),
            categorias_json(&self.categorias_despesa),
            self.notas_emitidas,
            self.notas_valor,
            escapar(&fmt_brl(self.notas_valor)),
            self.notas_pagas,
            self.notas_pagas_valor,
            escapar(&fmt_brl(self.notas_pagas_valor)),
            self.notas_a_receber,
            self.notas_a_receber_valor,
            escapar(&fmt_brl(self.notas_a_receber_valor)),
            self.notas_canceladas,
            impostos.join(","),
            self.impostos_a_vencer,
            escapar(&fmt_brl(self.impostos_a_vencer)),
            self.impostos_vencidos,
            escapar(&fmt_brl(self.impostos_vencidos)),
            self.impostos_proximos_30d,
            escapar(&fmt_brl(self.impostos_proximos_30d)),
            self.impostos_pagos,
            escapar(&fmt_brl(self.impostos_pagos)),
            alertas.join(","),
        )
    }
}
