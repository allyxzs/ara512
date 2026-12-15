use ara512::exemplo::{demo_json, livro_demo, LIVRO_JSON};
use ara512::grafico::grafico_svg;
use ara512::json;
use ara512::nucleo::{
    analisar, dias_desde_epoch, fmt_brl, livro_do_json, rotulo_mes, validar_data, HOJE_DEMO,
};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[test]
fn formata_reais_com_centavos() {
    assert_eq!(fmt_brl(0), "R$ 0,00");
    assert_eq!(fmt_brl(18990), "R$ 189,90");
    assert_eq!(fmt_brl(2095680), "R$ 20.956,80");
    assert_eq!(fmt_brl(123456789), "R$ 1.234.567,89");
    assert_eq!(fmt_brl(-45050), "-R$ 450,50");
}

#[test]
fn datas_civis_e_validacao() {
    assert_eq!(dias_desde_epoch("1970-01-01").unwrap(), 0);
    assert_eq!(
        dias_desde_epoch("2026-12-15").unwrap() - dias_desde_epoch("2026-12-10").unwrap(),
        5
    );
    assert!(validar_data("2024-02-29").is_ok()); // bissexto
    assert!(validar_data("2026-02-29").is_err());
    assert!(validar_data("2026-13-01").is_err());
    assert!(validar_data("15/12/2026").is_err());
    assert_eq!(rotulo_mes("2026-12"), "dez/2026");
}

#[test]
fn resumo_da_demo_confere() {
    let livro = livro_demo();
    let r = analisar(&livro, HOJE_DEMO).unwrap();
    assert_eq!(r.meses.len(), 3);
    assert_eq!(
        (r.meses[0].receitas, r.meses[0].despesas, r.meses[0].saldo),
        (730000, 119890, 610110)
    );
    assert_eq!(
        (r.meses[1].receitas, r.meses[1].despesas, r.meses[1].saldo),
        (930000, 309890, 620110)
    );
    assert_eq!(
        (r.meses[2].receitas, r.meses[2].despesas, r.meses[2].saldo),
        (970000, 104540, 865460)
    );
    assert_eq!((r.receitas, r.despesas, r.saldo), (2630000, 534320, 2095680));
    assert_eq!(r.margem_pct, 79.7);
    assert_eq!(r.meses[0].margem_pct, 83.6);
    assert_eq!(r.meses[1].margem_pct, 66.7);
    assert_eq!(r.meses[2].margem_pct, 89.2);
}

#[test]
fn categorias_ordenadas_por_valor() {
    let r = analisar(&livro_demo(), HOJE_DEMO).unwrap();
    assert_eq!(r.categorias_despesa[0], ("estrutura".to_string(), 251970));
    assert_eq!(r.categorias_despesa[1], ("equipamentos".to_string(), 149900));
    assert_eq!(r.categorias_receita[0], ("consultoria".to_string(), 1350000));
    let soma_despesa: i64 = r.categorias_despesa.iter().map(|(_, v)| v).sum();
    assert_eq!(soma_despesa, r.despesas);
}

#[test]
fn notas_emitidas_pagas_e_a_receber() {
    let r = analisar(&livro_demo(), HOJE_DEMO).unwrap();
    assert_eq!(r.notas_emitidas, 7); // cancelada não conta
    assert_eq!(r.notas_valor, 2630000);
    assert_eq!((r.notas_pagas, r.notas_pagas_valor), (5, 1990000));
    assert_eq!((r.notas_a_receber, r.notas_a_receber_valor), (2, 640000));
    assert_eq!(r.notas_canceladas, 1);
}

#[test]
fn impostos_situacoes_e_totais() {
    let r = analisar(&livro_demo(), HOJE_DEMO).unwrap();
    let situacoes: Vec<&str> = r.impostos.iter().map(|i| i.situacao.as_str()).collect();
    assert_eq!(situacoes, vec!["pago", "vencido", "vence hoje", "a vencer", "a vencer"]);
    assert_eq!(r.impostos[1].dias, -5); // ISS venceu em 10/12
    assert_eq!(r.impostos[3].dias, 5); // DAS vence em 20/12
    assert_eq!(r.impostos_a_vencer, 150800);
    assert_eq!(r.impostos_vencidos, 18600);
    assert_eq!(r.impostos_proximos_30d, 92600);
    assert_eq!(r.impostos_pagos, 43800);
}

#[test]
fn alertas_da_demo() {
    let r = analisar(&livro_demo(), HOJE_DEMO).unwrap();
    assert_eq!(r.alertas.len(), 4);
    assert!(r.alertas.iter().any(|a| a.contains("vencido há 5 dia(s)")));
    assert!(r.alertas.iter().any(|a| a.contains("vence hoje")));
    assert!(r.alertas.iter().any(|a| a.contains("vence em 5 dia(s)")));
    assert!(r.alertas.iter().any(|a| a.contains("nota 2026-042") && a.contains("27 dias")));
}

#[test]
fn mes_no_vermelho_vira_alerta() {
    let v = json::analisar(
        r#"{"referencia":"2026-12-15","lancamentos":[
            {"data":"2026-12-01","tipo":"receita","descricao":"x","valor":100},
            {"data":"2026-12-02","tipo":"despesa","descricao":"y","valor":250.5}]}"#,
    )
    .unwrap();
    let r = analisar(&livro_do_json(&v).unwrap(), HOJE_DEMO).unwrap();
    assert_eq!(r.saldo, -15050);
    assert!(r.alertas.iter().any(|a| a.contains("no vermelho")));
}

#[test]
fn livro_invalido_e_erro_claro() {
    let tipo_errado = json::analisar(
        r#"{"lancamentos":[{"data":"2026-12-01","tipo":"entrada","descricao":"x","valor":10}]}"#,
    )
    .unwrap();
    assert!(livro_do_json(&tipo_errado).unwrap_err().contains("tipo"));
    let valor_zero = json::analisar(
        r#"{"lancamentos":[{"data":"2026-12-01","tipo":"receita","descricao":"x","valor":0}]}"#,
    )
    .unwrap();
    assert!(livro_do_json(&valor_zero).is_err());
    let status_errado = json::analisar(
        r#"{"notas":[{"numero":"1","data":"2026-12-01","cliente":"x","valor":10,"status":"voando"}]}"#,
    )
    .unwrap();
    assert!(livro_do_json(&status_errado).unwrap_err().contains("status"));
    let competencia_errada = json::analisar(
        r#"{"impostos":[{"nome":"DAS","competencia":"dez/2026","vencimento":"2026-12-20","valor":10}]}"#,
    )
    .unwrap();
    assert!(livro_do_json(&competencia_errada).is_err());
}

#[test]
fn livro_reenviavel_sem_perder_centavo() {
    // a página recebe valor_centavos e devolve o mesmo JSON
    let livro = livro_demo();
    let de_volta = livro_do_json(&json::analisar(&livro.json()).unwrap()).unwrap();
    assert_eq!(de_volta, livro);
}

#[test]
fn json_parser_e_escape() {
    let v = json::analisar(r#"{"a":[1,2.5,"xç\n",true,null],"b":{"c":"d"}}"#).unwrap();
    assert_eq!(v.get("b").unwrap().get("c").unwrap().texto(), Some("d"));
    assert_eq!(json::escapar("a\"b\nç"), "\"a\\\"b\\nç\"");
    assert!(json::analisar("{invalido").is_err());
    assert!(json::analisar(LIVRO_JSON).is_ok());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(demo_json(), demo_json());
    assert!(demo_json().contains("\"saldo_centavos\":2095680"));
    assert!(demo_json().contains("\"saldo_fmt\":\"R$ 20.956,80\""));
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.contains("R$ 9.700,00"));
    let asset = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/grafico.svg"
    ))
    .unwrap();
    assert_eq!(svg, asset);
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let porta = 15120;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara512"))
        .args(["serve", &porta.to_string()])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let _servidor = Servidor(filho);
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            health = requisicao(
                porta,
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("200 OK"), "health: {health}");
    assert!(health.contains("{\"ok\":true,\"agente\":\"ara512\",\"porta\":15120}"));

    let demo = requisicao(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(demo.contains("\"saldo_centavos\":2095680"));

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(pagina.contains("Livro-Caixa"));
    assert!(pagina.contains("calculadora"));
    assert!(pagina.contains("não calcula"));

    let corpo = r#"{"referencia":"2026-12-15","lancamentos":[{"data":"2026-12-01","tipo":"receita","descricao":"x","valor":1000},{"data":"2026-12-02","tipo":"despesa","descricao":"y","valor":250.5}],"notas":[],"impostos":[]}"#;
    let pedido = format!(
        "POST /api/resumo HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = requisicao(porta, &pedido);
    assert!(resposta.contains("\"saldo_centavos\":74950"), "resposta: {resposta}");

    let corpo_ruim = r#"{"lancamentos":[{"data":"2026-12-01","tipo":"entrada","descricao":"x","valor":1}]}"#;
    let pedido = format!(
        "POST /api/resumo HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo_ruim.len(),
        corpo_ruim
    );
    assert!(requisicao(porta, &pedido).contains("400"));

    let nao_existe = requisicao(porta, "GET /nada HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(nao_existe.contains("404"));
}
