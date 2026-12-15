//! ARA 512 · Contabilidade Pessoal — livro-caixa local do autônomo:
//! receitas e despesas, notas emitidas, impostos a vencer informados
//! pelo usuário e resumo mensal. Só stdlib: nenhuma crate externa,
//! nenhuma rede (o servidor escuta apenas em 127.0.0.1).
//!
//! Ressalva: este agente organiza o que o usuário informa. Ele NÃO
//! substitui um contador e NÃO calcula imposto devido por regra
//! fiscal — valores e vencimentos de impostos são os que o usuário
//! digita no arquivo.

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
