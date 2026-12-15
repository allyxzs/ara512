# ARA 512 — Contabilidade Pessoal

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo do ARA 512: livro-caixa de capa dura com calculadora ao lado">

**O livro-caixa do autônomo: notas, impostos e organização fiscal sem sair da sua máquina.**

Agente de domínio da família ARA para quem trabalha por conta própria:
receitas e despesas lançamento a lançamento, resumo mensal com margem,
notas emitidas/pagas/a receber e os impostos a vencer que você mesmo
informa, com alerta de vencimento — tudo local, em Rust só com a
biblioteca padrão, dinheiro contado em centavos inteiros (nada de erro
de arredondamento em soma de livro-caixa).

> **Ressalva honesta:** este agente **organiza o que você informa**. Ele
> **não substitui um contador** e **não calcula imposto devido por regra
> fiscal** — nome, competência, vencimento e valor de cada imposto são
> os que você digita no arquivo. Para apuração, enquadramento e
> obrigações, fale com um profissional de contabilidade.

![print da interface](assets/print.png)

## O que ele faz

- **Livro-caixa**: lançamentos de receita/despesa com data, descrição,
  categoria e valor; saldo acumulado lançamento a lançamento e totais
  do período.
- **Resumo mensal**: receitas, despesas, saldo e margem
  (saldo ÷ receitas) mês a mês, mais o ranking de categorias de
  receita e de despesa.
- **Notas emitidas**: quantas foram emitidas (canceladas não contam),
  quanto já foi pago e quanto está a receber — com alerta quando uma
  nota passa de 20 dias sem pagamento.
- **Impostos a vencer (informados por você)**: situação de cada um
  (pago, vencido, vence hoje, a vencer), total a pagar, vencidos,
  próximos 30 dias e já pagos — com alerta para vencido, vence hoje e
  vence em até 7 dias.
- **Alertas honestos**: imposto vencido/vencendo, nota a receber
  antiga e mês que fechou no vermelho.

## Exemplo real (demo determinística, 2026-12-15)

Os dados fictícios de `exemplo/contabilidade.json` (uma autônoma
inventada, out–dez/2026) resumem assim — saída real de
`./bin/ara512 resumo exemplo/contabilidade.json --hoje 2026-12-15`:

```text
Livro-caixa de Marina Exemplo (dados fictícios) (referência 2026-12-15)

Resumo mensal
  out/2026  receitas  R$ 7.300,00 · despesas  R$ 1.198,90 · saldo  R$ 6.101,10 (margem 83,6%)
  nov/2026  receitas  R$ 9.300,00 · despesas  R$ 3.098,90 · saldo  R$ 6.201,10 (margem 66,7%)
  dez/2026  receitas  R$ 9.700,00 · despesas  R$ 1.045,40 · saldo  R$ 8.654,60 (margem 89,2%)
  TOTAL  receitas R$ 26.300,00 · despesas  R$ 5.343,20 · saldo R$ 20.956,80 (margem 79,7%)

Notas: 7 emitidas (R$ 26.300,00) · 5 pagas (R$ 19.900,00) · 2 a receber (R$ 6.400,00) · 1 cancelada(s)

Impostos informados por você (o agente não calcula imposto devido)
  DAS (valor informado) · competência 2026-10 · vence 2026-11-20 · R$ 438,00 · pago
  ISS mensal (valor informado) · competência 2026-11 · vence 2026-12-10 · R$ 186,00 · vencido
  INSS (valor informado) · competência 2026-11 · vence 2026-12-15 · R$ 182,00 · vence hoje
  DAS (valor informado) · competência 2026-11 · vence 2026-12-20 · R$ 558,00 · a vencer
  DAS (valor informado) · competência 2026-12 · vence 2027-01-20 · R$ 582,00 · a vencer
  a pagar: R$ 1.508,00 (vencidos: R$ 186,00 · próximos 30 dias: R$ 926,00) · já pagos: R$ 438,00

Alertas
  ⚠ imposto vencido há 5 dia(s): ISS mensal (valor informado) (nov/2026) — R$ 186,00
  ⚠ imposto vence hoje: INSS (valor informado) (nov/2026) — R$ 182,00
  ⚠ imposto vence em 5 dia(s): DAS (valor informado) (nov/2026) — R$ 558,00
  ⚠ nota 2026-042 (Cliente Beta) a receber há 27 dias — R$ 1.200,00
```

![receitas × despesas por mês](assets/grafico.svg)

O gráfico acima é gerado pelo próprio código do agente
(`./bin/ara512 grafico`) e conferido byte a byte no CI.

## Como rodar

Só Rust (cargo) — nenhuma crate externa é baixada.

```bash
./bin/ara512 demo                                     # demonstração offline (JSON)
./bin/ara512 serve                                    # interface web local
./bin/ara512 resumo exemplo/contabilidade.json --hoje 2026-12-15
./bin/ara512 grafico assets/grafico.svg
make test                                             # 13 testes, 100% offline
```

## Interface web

`./bin/ara512 serve` abre um **livro-caixa de capa dura verde com
filete dourado** sobre a mesa de madeira, em
<http://127.0.0.1:5120> (só localhost):

- **Página esquerda**: os lançamentos em páginas pautadas, com colunas
  de crédito, débito e saldo acumulado;
- **Página direita**: resumo mensal, notas com carimbos
  (PAGA / A RECEBER / CANCELADA), impostos com carimbos
  (PAGO / VENCIDO / VENCE HOJE / EM xD) e os alertas;
- **Calculadora de mesa** ao lado do livro, funcional de verdade
  (soma, subtrai, multiplica, divide, porcentagem);
- **Papeleta "Lançar no livro"**: adicione um lançamento e o resumo
  recalcula na hora pela API local.

## API JSON (local)

| rota | o que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara512","porta":5120}` |
| `GET /api/demo` | demo completa: livro + resumo |
| `POST /api/resumo` | o livro em JSON → livro + resumo recalculado |

## Formato dos seus dados

Veja `exemplo/contabilidade.json`: `autonomo`, `referencia`
(data de referência), `lancamentos` (data, tipo receita/despesa,
descrição, categoria, valor em reais), `notas` (número, data, cliente,
valor, status emitida/paga/cancelada) e `impostos` (nome, competência
AAAA-MM, vencimento, valor, pago). Copie, troque pelos seus números
reais e aponte a CLI para o seu arquivo. Os valores de imposto são
sempre os que você informar — o agente não apura imposto devido.

## Privacidade

Tudo local e privado: o servidor escuta só em `127.0.0.1`, não há rede
externa, telemetria nem dependências além da biblioteca padrão do Rust.
Seu faturamento e seus impostos não saem da sua máquina.

## Testes

```bash
make test    # cargo test: núcleo, JSON, demo, gráfico e servidor
make check   # testes + gráfico conferido byte a byte
```

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
