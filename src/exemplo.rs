//! Dados da demo = o arquivo de `exemplo/` (embutido na compilação),
//! para a demonstração ser determinística e 100% offline. São dados
//! fictícios de uma autônoma inventada, com data de referência fixa.

use crate::json;
use crate::nucleo::{analisar, livro_do_json, Livro, HOJE_DEMO};

pub const LIVRO_JSON: &str = include_str!("../exemplo/contabilidade.json");

pub fn livro_demo() -> Livro {
    livro_do_json(&json::analisar(LIVRO_JSON).expect("exemplo/contabilidade.json válido"))
        .expect("livro da demo")
}

/// JSON completo da demo: o livro (reenviável) + o resumo calculado.
pub fn demo_json() -> String {
    let livro = livro_demo();
    let resumo = analisar(&livro, HOJE_DEMO).expect("resumo da demo");
    format!(
        "{{\"hoje\":{},\"livro\":{},\"resumo\":{}}}",
        json::escapar(HOJE_DEMO),
        livro.json(),
        resumo.json()
    )
}
