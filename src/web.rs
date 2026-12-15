//! UI-objeto do ARA 512: um livro-caixa de capa dura verde sobre a
//! mesa, páginas pautadas com colunas de crédito/débito/saldo e uma
//! calculadora de mesa ao lado (funcional). Servidor HTTP mínimo só
//! com stdlib, apenas em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::demo_json;
use crate::json::{self, escapar};
use crate::nucleo::{analisar, livro_do_json};

pub const PORTA_PADRAO: u16 = 5120;

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 512 — Contabilidade Pessoal · livro-caixa</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#2e2118;
background:
 repeating-linear-gradient(93deg,#5d4128 0 90px,#543a23 90px 180px,#63472d 180px 270px);
min-height:100vh;padding:24px 14px 40px}
h1{color:#f3e5c3;text-align:center;margin:0;font-size:30px;letter-spacing:1px;
text-shadow:0 2px 3px rgba(0,0,0,.6)}
.sub{color:#e3d3ac;text-align:center;margin:6px 0 22px;font-style:italic}
.mesa{display:flex;gap:26px;justify-content:center;align-items:flex-start;flex-wrap:wrap}
/* ---- o livro de capa dura ---- */
.livro{background:#1f4636;border-radius:8px 16px 16px 8px;padding:18px 18px 18px 34px;
box-shadow:0 22px 44px rgba(0,0,0,.55),inset 0 0 0 3px #173528,inset 0 0 0 6px #c9a84c;
position:relative;max-width:880px;flex:1 1 640px}
.livro:before{content:"";position:absolute;left:12px;top:0;bottom:0;width:8px;
background:repeating-linear-gradient(#173528 0 46px,#c9a84c 46px 50px,#173528 50px 96px);
border-radius:4px}
.capa-rotulo{color:#e8cf8f;text-align:center;letter-spacing:4px;font-variant:small-caps;
font-weight:bold;margin-bottom:12px;font-size:15px}
.paginas{display:flex;gap:0}
.pagina{flex:1;background:
 repeating-linear-gradient(#fbf4df 0 25px,#e7d9b8 25px 26px);
padding:16px 16px 14px;min-height:430px;position:relative}
.pagina.esquerda{border-radius:4px 0 0 4px;box-shadow:inset -14px 0 18px -12px rgba(90,64,20,.55)}
.pagina.direita{border-radius:0 4px 4px 0;box-shadow:inset 14px 0 18px -12px rgba(90,64,20,.55)}
.pagina h2{margin:0 0 10px;font-size:16px;font-variant:small-caps;letter-spacing:2px;
border-bottom:3px double #8a6a3d;padding-bottom:5px;text-align:center}
table{width:100%;border-collapse:collapse;font-size:13.5px}
th{font-variant:small-caps;letter-spacing:1px;color:#6d4f22;border-bottom:2px solid #b3402e;
padding:3px 4px;text-align:right}
th:first-child,th:nth-child(2){text-align:left}
td{padding:3.5px 4px;text-align:right;font-variant-numeric:tabular-nums;white-space:nowrap}
td:first-child{color:#6d4f22;text-align:left}
td.desc{text-align:left;white-space:normal}
.credito{color:#2e6f5e}.debito{color:#b3402e}
tr.total td{border-top:3px double #2e2118;font-weight:bold;padding-top:6px}
.carimbo{display:inline-block;border:2.5px solid #b3402e;color:#b3402e;font-weight:bold;
padding:0 7px;transform:rotate(-3deg);border-radius:3px;letter-spacing:1.5px;font-size:11px}
.carimbo.verde{border-color:#2e6f5e;color:#2e6f5e}
.carimbo.ambar{border-color:#a86a12;color:#a86a12}
.linha{display:flex;justify-content:space-between;gap:10px;padding:4px 2px;
border-bottom:1px dotted #c9b586;font-size:13.5px}
.alerta{color:#8f2f20;font-weight:bold;font-size:13px;padding:3px 2px}
.resumo-grande{text-align:center;margin:8px 0 4px}
.resumo-grande .saldo{font-size:30px;font-weight:bold;color:#1f4636}
.ressalva{font-size:12px;font-style:italic;color:#6d4f22;margin-top:12px;
border-top:1px dashed #c9b586;padding-top:8px}
/* ---- a calculadora de mesa ---- */
.calculadora{width:238px;background:linear-gradient(#e8e0cc,#d8cdae);border-radius:14px;
padding:16px 14px 14px;box-shadow:0 16px 32px rgba(0,0,0,.5),inset 0 2px 0 #fff8e6;
border:2px solid #a99a76;transform:rotate(1.2deg)}
.calculadora .marca{text-align:center;font-variant:small-caps;letter-spacing:3px;
color:#6d5c3a;font-weight:bold;font-size:13px;margin-bottom:8px}
.visor{background:#cfe0c3;border:3px inset #8a9a7a;border-radius:5px;text-align:right;
font:26px 'Courier New',monospace;padding:8px 10px;color:#22301c;min-height:52px;
overflow:hidden;white-space:nowrap}
.teclas{display:grid;grid-template-columns:repeat(4,1fr);gap:7px;margin-top:12px}
.tecla{font:inherit;font-size:17px;padding:11px 0;cursor:pointer;border-radius:7px;
border:1px solid #8a7c5c;background:linear-gradient(#fdfaf0,#e9dfc4);color:#2e2118;
box-shadow:0 3px 0 #8a7c5c}
.tecla:active{transform:translateY(2px);box-shadow:0 1px 0 #8a7c5c}
.tecla.op{background:linear-gradient(#f3e2b8,#e2c98e);font-weight:bold}
.tecla.igual{background:linear-gradient(#3a7d68,#2e6f5e);color:#fff;border-color:#1f4d40;
box-shadow:0 3px 0 #1f4d40;grid-column:span 2}
.tecla.limpar{background:linear-gradient(#d97a68,#b3402e);color:#fff;border-color:#7e2b1e;
box-shadow:0 3px 0 #7e2b1e}
/* ---- papeleta de lançamento ---- */
.papeleta{max-width:880px;margin:24px auto 0;background:#fdf6e0;border:1px solid #c9b586;
box-shadow:4px 6px 14px rgba(0,0,0,.4);padding:16px 20px;transform:rotate(-.4deg)}
.papeleta h2{margin:0 0 10px;font-size:16px;font-variant:small-caps;letter-spacing:2px}
.papeleta form{display:flex;gap:9px;flex-wrap:wrap;align-items:end}
.papeleta label{font-size:12px;font-variant:small-caps;letter-spacing:1px;color:#6d4f22;
display:flex;flex-direction:column;gap:3px}
.papeleta input,.papeleta select{font:inherit;font-size:14px;padding:7px 8px;
border:none;border-bottom:2px solid #b3402e;background:transparent;color:#2e2118}
.papeleta button{font:inherit;font-size:15px;padding:8px 20px;cursor:pointer;
background:#1f4636;color:#f3e5c3;border:2px solid #c9a84c;border-radius:4px}
.rodape{text-align:center;color:#d8c69c;margin-top:22px;font-size:13px;font-style:italic}
@media(max-width:760px){.paginas{flex-direction:column}.pagina{min-height:0}
.pagina.esquerda{border-radius:4px 4px 0 0}.pagina.direita{border-radius:0 0 4px 4px}}
</style></head><body>
<h1>ARA 512 — Contabilidade Pessoal</h1>
<p class="sub">o livro-caixa do autônomo: notas, impostos e organização fiscal ·
100% local</p>
<div class="mesa">
  <div class="livro">
    <div class="capa-rotulo">Livro-Caixa · capa dura · uso do autônomo</div>
    <div class="paginas">
      <div class="pagina esquerda" id="pagina-lancamentos">abrindo o livro…</div>
      <div class="pagina direita" id="pagina-resumo"></div>
    </div>
  </div>
  <div class="calculadora" aria-label="calculadora de mesa">
    <div class="marca">Calculadora · 512</div>
    <div class="visor" id="visor">0</div>
    <div class="teclas" id="teclas"></div>
  </div>
</div>
<div class="papeleta">
  <h2>Lançar no livro</h2>
  <form id="form-lancamento">
    <label>data <input type="date" id="f-data" required></label>
    <label>tipo <select id="f-tipo"><option value="receita">receita</option>
      <option value="despesa">despesa</option></select></label>
    <label>descrição <input id="f-descricao" size="26" required
      placeholder="ex.: Consultoria — Cliente Alfa"></label>
    <label>categoria <input id="f-categoria" size="14" value="consultoria"></label>
    <label>valor (R$) <input type="number" id="f-valor" step="0.01" min="0.01" required></label>
    <button type="submit">Lançar ✎</button>
  </form>
  <p class="ressalva">O lançamento entra no livro desta sessão e o resumo recalcula
  na hora, nesta máquina. Para guardar de vez, anote no seu arquivo JSON
  (veja <i>exemplo/contabilidade.json</i>) e rode
  <i>ara512 resumo seu-arquivo.json</i>.</p>
</div>
<p class="rodape">organiza o que você informa — não substitui contador e não calcula
imposto devido por regra fiscal</p>
<script>
let dados=null;
const $=id=>document.getElementById(id);
const esc=s=>String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");
const diaMes=d=>d.slice(8,10)+"/"+d.slice(5,7);
async function carregar(){
  dados=await (await fetch("/api/demo")).json();
  $("f-data").value=dados.hoje;
  desenhar();
}
function desenhar(){
  const livro=dados.livro, r=dados.resumo;
  const linhas=livro.lancamentos.map(l=>`<tr><td>${diaMes(l.data)}</td>
    <td class="desc">${esc(l.descricao)}<br><small>${esc(l.categoria)}</small></td>
    <td class="credito">${l.tipo==="receita"?l.valor_fmt.replace("R$ ",""):"—"}</td>
    <td class="debito">${l.tipo==="despesa"?l.valor_fmt.replace("R$ ",""):"—"}</td>
    <td>${l.saldo_apos_fmt.replace("R$ ","")}</td></tr>`).join("");
  $("pagina-lancamentos").innerHTML=`<h2>Lançamentos — ${esc(livro.autonomo)}</h2>
  <table><tr><th>data</th><th>histórico</th><th>crédito</th><th>débito</th><th>saldo</th></tr>
  ${linhas}
  <tr class="total"><td colspan="2">totais do período</td>
    <td class="credito">${r.receitas_fmt.replace("R$ ","")}</td>
    <td class="debito">${r.despesas_fmt.replace("R$ ","")}</td>
    <td>${r.saldo_fmt.replace("R$ ","")}</td></tr></table>
  <p class="ressalva">valores em reais; crédito = receita, débito = despesa,
  saldo acumulado lançamento a lançamento.</p>`;
  const carimboImp=i=>i.situacao==="pago"?`<span class="carimbo verde">PAGO</span>`
    :i.situacao==="vencido"?`<span class="carimbo">VENCIDO</span>`
    :i.situacao==="vence hoje"?`<span class="carimbo">VENCE HOJE</span>`
    :`<span class="carimbo ambar">EM ${i.dias}D</span>`;
  const carimboNota=n=>n.status==="paga"?`<span class="carimbo verde">PAGA</span>`
    :n.status==="cancelada"?`<span class="carimbo">CANCELADA</span>`
    :`<span class="carimbo ambar">A RECEBER</span>`;
  $("pagina-resumo").innerHTML=`<h2>Resumo mensal</h2>
  <table><tr><th style="text-align:left">mês</th><th>receitas</th><th>despesas</th><th>saldo</th></tr>
  ${r.meses.map(m=>`<tr><td>${m.rotulo}</td>
    <td class="credito">${m.receitas_fmt.replace("R$ ","")}</td>
    <td class="debito">${m.despesas_fmt.replace("R$ ","")}</td>
    <td><b>${m.saldo_fmt.replace("R$ ","")}</b></td></tr>`).join("")}</table>
  <div class="resumo-grande"><div>saldo do período (margem
    ${String(r.margem_pct).replace(".",",")}%)</div>
    <div class="saldo">${r.saldo_fmt}</div></div>
  <h2 style="margin-top:14px">Notas emitidas</h2>
  ${livro.notas.map(n=>`<div class="linha"><span>${esc(n.numero)} ·
    ${esc(n.cliente)}</span><span>${n.valor_fmt} ${carimboNota(n)}</span></div>`).join("")}
  <div class="linha"><b>a receber</b><b>${r.notas.a_receber_fmt}
    (${r.notas.a_receber} nota(s))</b></div>
  <h2 style="margin-top:14px">Impostos a vencer (informados por você)</h2>
  ${r.impostos.map(i=>`<div class="linha"><span>${esc(i.nome)}<br>
    <small>competência ${i.rotulo} · vence ${diaMes(i.vencimento)}/${i.vencimento.slice(0,4)}</small></span>
    <span>${i.fmt} ${carimboImp(i)}</span></div>`).join("")}
  <div class="linha"><b>a pagar</b><b>${r.impostos_a_vencer_fmt}</b></div>
  <div class="linha"><span>próximos 30 dias</span><span>${r.impostos_proximos_30d_fmt}</span></div>
  ${r.alertas.length?`<h2 style="margin-top:14px">Alertas</h2>
    ${r.alertas.map(a=>`<div class="alerta">⚠ ${esc(a)}</div>`).join("")}`:""}
  <p class="ressalva">Ressalva: este livro organiza o que você informa. Não
  substitui um contador e não calcula imposto devido por regra fiscal.</p>`;
}
$("form-lancamento").onsubmit=async ev=>{
  ev.preventDefault();
  dados.livro.lancamentos.push({data:$("f-data").value,tipo:$("f-tipo").value,
    descricao:$("f-descricao").value,categoria:$("f-categoria").value||"sem categoria",
    valor:parseFloat($("f-valor").value)});
  const r=await fetch("/api/resumo",{method:"POST",
    headers:{"Content-Type":"application/json"},body:JSON.stringify(dados.livro)});
  const resposta=await r.json();
  if(r.ok){dados=resposta;desenhar();$("f-descricao").value="";$("f-valor").value="";}
  else alert("não lancei: "+(resposta.erro||r.status));
};
/* calculadora de mesa: acumulador + operador, sem eval */
let visor="0", acumulador=null, operador=null, esperando=false;
const fmtCalc=n=>n.toLocaleString("pt-BR",{maximumFractionDigits:2});
function mostrarCalc(){$("visor").textContent=visor;}
function calcular(){
  const atual=parseFloat(visor.replace(/\./g,"").replace(",","."));
  if(acumulador===null||operador===null){acumulador=atual;return;}
  if(operador==="+")acumulador+=atual;
  else if(operador==="−")acumulador-=atual;
  else if(operador==="×")acumulador*=atual;
  else if(operador==="÷")acumulador=atual===0?NaN:acumulador/atual;
  visor=isNaN(acumulador)?"erro":fmtCalc(acumulador);
}
function tecla(t){
  if(/[0-9]/.test(t)){visor=(esperando||visor==="0"||visor==="erro")?t:visor+t;esperando=false;}
  else if(t===","){if(esperando){visor="0,";esperando=false;}
    else if(!visor.includes(","))visor+=",";}
  else if(t==="C"){visor="0";acumulador=null;operador=null;esperando=false;}
  else if(t==="%"){const n=parseFloat(visor.replace(/\./g,"").replace(",","."));
    visor=fmtCalc(n/100);}
  else if(t==="="){calcular();operador=null;esperando=true;}
  else{calcular();operador=t;esperando=true;}
  mostrarCalc();
}
$("teclas").innerHTML=["7","8","9","÷","4","5","6","×","1","2","3","−",
  "0",",","%","+","C","="].map(t=>
  `<button class="tecla ${"÷×−+".includes(t)?"op":t==="="?"igual":t==="C"?"limpar":""}"
   data-t="${t}">${t}</button>`).join("");
document.querySelectorAll(".tecla").forEach(b=>b.onclick=()=>tecla(b.dataset.t));
carregar();
</script></body></html>
"#;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = if codigo == 200 {
        "200 OK"
    } else if codigo == 404 {
        "404 Not Found"
    } else {
        "400 Bad Request"
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn tratar(mut stream: std::net::TcpStream, porta: u16) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    // lê cabeçalhos e corpo conforme Content-Length
    let mut corpo_inicio = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if corpo_inicio.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        corpo_inicio = Some(pos + 4);
                        let cabecalhos = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(inicio) = corpo_inicio {
                    if buf.len() >= inicio + tamanho_corpo {
                        break;
                    }
                }
                if buf.len() > 2_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf);
    let mut partes = texto.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let corpo = corpo_inicio.map(|i| &texto[i..]).unwrap_or("");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara512\",\"porta\":{porta}}}"),
        ),
        ("GET", "/api/demo") => {
            responder(&mut stream, 200, "application/json; charset=utf-8", &demo_json())
        }
        ("POST", "/api/resumo") => {
            let resultado = json::analisar(corpo)
                .and_then(|v| livro_do_json(&v))
                .and_then(|livro| {
                    let hoje = livro.referencia.clone();
                    analisar(&livro, &hoje).map(|resumo| (livro, hoje, resumo))
                });
            match resultado {
                Ok((livro, hoje, resumo)) => responder(
                    &mut stream,
                    200,
                    "application/json; charset=utf-8",
                    &format!(
                        "{{\"hoje\":{},\"livro\":{},\"resumo\":{}}}",
                        escapar(&hoje),
                        livro.json(),
                        resumo.json()
                    ),
                ),
                Err(e) => responder(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", escapar(&e)),
                ),
            }
        }
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 512 Contabilidade Pessoal em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(stream) => {
                std::thread::spawn(move || tratar(stream, porta));
            }
            Err(_) => break,
        }
    }
    Ok(())
}
