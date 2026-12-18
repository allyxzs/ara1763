//! Local HTTP server on 127.0.0.1:17630 only (std::net, no crates).
use crate::nucleo::{analyze, demo_json, parse_input, report_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1763 — Fencing Bout Notebook</title>
<style>
*{box-sizing:border-box}:root{--accent:#f472b6}
body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#f472b633,transparent 60%),linear-gradient(160deg,#070b13,#0b101c 55%,#070b13);color:#eef2f8;min-height:100vh}
.wrap{max-width:1140px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
.badge{color:var(--accent);font-weight:900;letter-spacing:.22em}
h1{font-size:clamp(28px,5vw,46px);margin:4px 0;line-height:1.05}h2{margin:0 0 14px;font-size:20px}
.sub{color:#9fb0c3;max-width:660px;line-height:1.5}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);padding:5px;border-radius:999px;border:1px solid rgba(255,255,255,.1)}
.langs button{border:0;background:transparent;color:#eef2f8;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:800}
.langs button.on{background:var(--accent);color:#08101c}
.grid{display:grid;gap:18px;margin-top:20px;grid-template-columns:1fr}
@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(17,24,39,.78);border:1px solid #f472b655;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.45);min-width:0}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:12px;margin-top:16px}
.metric{background:rgba(255,255,255,.05);border-radius:18px;padding:16px;min-width:0}
.metric b{font-size:clamp(22px,4vw,34px);display:block;color:var(--accent);overflow-wrap:anywhere}
.metric span,.fld span{color:#9fb0c3;font-size:13px}
form{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
.fld{display:flex;flex-direction:column;gap:6px;flex:1 1 150px;min-width:0}
.fld.wide{flex:1 1 100%}
.fld.check{flex-direction:row;align-items:center;gap:10px;background:rgba(255,255,255,.04);padding:12px;border-radius:14px}
input,select,textarea{background:#0a0f1a;border:1px solid #334155;color:#eef2f8;border-radius:12px;padding:12px;font-size:16px;width:100%;font-family:inherit}
input[type=checkbox]{width:22px;height:22px;accent-color:var(--accent);flex:none}
button.go{background:var(--accent);color:#08101c;border:0;border-radius:999px;padding:13px 26px;font-weight:900;cursor:pointer}
button.ghost{background:transparent;color:var(--accent);border:1px solid var(--accent);border-radius:999px;padding:12px 20px;font-weight:800;cursor:pointer}
table{width:100%;border-collapse:collapse;font-size:14px}
th,td{padding:9px 6px;border-bottom:1px solid rgba(255,255,255,.08);text-align:left;overflow-wrap:anywhere}
th{color:var(--accent)}td:last-child,th:last-child{text-align:right}
.scroll{overflow-x:auto}
.motif-note{color:#9fb0c3;text-align:center}
.notes li{margin:6px 0;color:#cbd5e1}
.disclaimer{border-color:#f59e0b66;color:#e7dcc3;line-height:1.55}
footer{color:#8fa1b5;margin-top:22px;font-size:13px}
svg.bars{width:100%;height:auto;display:block}
.piste{position:relative;height:120px;border-radius:16px;background:linear-gradient(90deg,#2a0f1e,#3b1228 50%,#2a0f1e);border:1px solid var(--accent);overflow:hidden;margin-bottom:12px}.piste-line{position:absolute;left:0;right:0;top:50%;height:3px;background:var(--accent);opacity:.7}.piste-mark{position:absolute;top:12px;bottom:12px;width:2px;background:rgba(255,255,255,.35)}.fencer{position:absolute;top:38px;width:22px;height:44px;border-radius:11px;transform:translateX(-50%);transition:left .15s}.fa{background:#f8fafc;box-shadow:0 0 18px rgba(244,114,182,.8)}.fb{background:var(--accent);box-shadow:0 0 18px rgba(244,114,182,.8)}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1763</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><div class="piste"><div class="piste-line"></div><span class="fencer fa" id="fencerA"></span><span class="fencer fb" id="fencerB"></span><span class="piste-mark" style="left:7%"></span><span class="piste-mark" style="left:50%"></span><span class="piste-mark" style="left:93%"></span></div><label class="fld"><span data-i18n="piste_slider"></span><input id="pisteRange" type="range" min="60" max="320" value="180"></label><p class="motif-note" id="pisteVal">180 cm</p><div id="hero"></div><div class="metrics" id="metrics"></div></section>
<section class="card"><h2 data-i18n="inputs"></h2>
<form id="form"><label class="fld"><span data-i18n="in_target"></span><input id="f_target" type="number" step="any" value="15"></label><label class="fld"><span data-i18n="in_scoreYou"></span><input id="f_scoreYou" type="number" step="any" value="11"></label><label class="fld"><span data-i18n="in_scoreOpponent"></span><input id="f_scoreOpponent" type="number" step="any" value="9"></label><label class="fld"><span data-i18n="in_attacks"></span><input id="f_attacks" type="number" step="any" value="16"></label><label class="fld"><span data-i18n="in_landedAttacks"></span><input id="f_landedAttacks" type="number" step="any" value="6"></label><label class="fld"><span data-i18n="in_parries"></span><input id="f_parries" type="number" step="any" value="10"></label><label class="fld"><span data-i18n="in_landedParries"></span><input id="f_landedParries" type="number" step="any" value="3"></label><label class="fld"><span data-i18n="in_ripostes"></span><input id="f_ripostes" type="number" step="any" value="8"></label><label class="fld"><span data-i18n="in_landedRipostes"></span><input id="f_landedRipostes" type="number" step="any" value="2"></label><button class="go" type="submit" data-i18n="calculate"></button>
<button class="ghost" type="button" id="demoBtn" data-i18n="demo"></button></form>
<h2 style="margin-top:20px" data-i18n="result"></h2><div id="rows"></div>
<div class="scroll" id="tableWrap"></div>
<h2 style="margin-top:18px" data-i18n="notes"></h2><ul class="notes" id="notes"></ul></section>
</div>
<section class="card disclaimer" style="margin-top:18px"><h2 data-i18n="disclaimer"></h2><p data-i18n="disclaimerText"></p></section>
<footer data-i18n="footer"></footer></div>
<script>
var I18N = {"en": {"subtitle": "Read the bout touch by touch: distance, blade actions and what to try next.", "hero": "Piste strip duel", "inputs": "Your inputs", "calculate": "Calculate", "demo": "Load demo", "result": "Result", "notes": "Notes", "disclaimer": "Honest limits & safety", "footer": "ARA 1763 · local and private · 127.0.0.1:17630 · no data leaves this machine", "error": "Check the inputs and try again.", "language": "Language", "title": "Fencing Bout Notebook", "in_target": "Target touches", "in_scoreYou": "Your score", "in_scoreOpponent": "Opponent score", "in_attacks": "Attacks tried", "in_landedAttacks": "Attacks landed", "in_parries": "Parries tried", "in_landedParries": "Parry-riposte touches", "in_ripostes": "Ripostes tried", "in_landedRipostes": "Ripostes landed", "m_left": "Touches you need", "m_win": "Win chance % (heuristic)", "m_eff": "Blade efficiency %", "m_tempo": "Tempo read", "r_neededOpp": "Touches opponent needs", "r_best": "Best action so far", "r_distance": "Distance cue", "r_recommendation": "Next tactic", "act_attack": "Direct attack", "act_parry": "Parry – riposte", "act_riposte": "Riposte / counter-time", "act_none": "No landed action yet", "dist_close": "You score close: keep the measure short", "dist_long": "Prepare with footwork, finish from lunge distance", "dist_reset": "Reset distance after every phrase", "rec_press": "Ahead: press with simple actions, avoid doubles", "rec_chase": "Behind: change tempo and invite the attack", "rec_level": "Level: win the next touch with your best action", "rec_done": "Bout decided: log what worked", "h_action": "Action", "h_tried": "Tried", "h_landed": "Landed", "h_rate": "Rate %", "note_mask": "Check mask, glove and weapon before every bout.", "note_distance": "Distance first: most touches are won with the feet.", "piste_slider": "Distance between fencers", "disclaimerText": "Notebook and planning aid only. Fence with certified protective equipment, checked weapons and supervision under your federation's rules; stop with pain or equipment failure. Win-chance figures are a simple heuristic, not a prediction."}, "pt": {"subtitle": "Leia o combate toque a toque: distância, ações de lâmina e o próximo passo.", "hero": "Duelo na pista", "inputs": "Suas entradas", "calculate": "Calcular", "demo": "Carregar demo", "result": "Resultado", "notes": "Notas", "disclaimer": "Limites honestos e segurança", "footer": "ARA 1763 · local e privado · 127.0.0.1:17630 · nenhum dado sai desta máquina", "error": "Confira as entradas e tente de novo.", "language": "Idioma", "title": "Fencing Bout Notebook", "in_target": "Toques para vencer", "in_scoreYou": "Seu placar", "in_scoreOpponent": "Placar do oponente", "in_attacks": "Ataques tentados", "in_landedAttacks": "Ataques que tocaram", "in_parries": "Paradas tentadas", "in_landedParries": "Toques de parada-resposta", "in_ripostes": "Respostas tentadas", "in_landedRipostes": "Respostas que tocaram", "m_left": "Toques que você precisa", "m_win": "Chance de vitória % (heurística)", "m_eff": "Eficiência de lâmina %", "m_tempo": "Leitura de ritmo", "r_neededOpp": "Toques que o oponente precisa", "r_best": "Melhor ação até aqui", "r_distance": "Dica de distância", "r_recommendation": "Próxima tática", "act_attack": "Ataque direto", "act_parry": "Parada – resposta", "act_riposte": "Resposta / contra-tempo", "act_none": "Nenhuma ação pontuou ainda", "dist_close": "Você pontua perto: mantenha a medida curta", "dist_long": "Prepare com footwork, finalize da distância de afundo", "dist_reset": "Reajuste a distância após cada frase", "rec_press": "À frente: pressione com ações simples, evite duplos", "rec_chase": "Atrás: mude o ritmo e convide o ataque", "rec_level": "Empate: vença o próximo toque com sua melhor ação", "rec_done": "Combate decidido: registre o que funcionou", "h_action": "Ação", "h_tried": "Tentadas", "h_landed": "Pontuaram", "h_rate": "Taxa %", "note_mask": "Confira máscara, luva e arma antes de cada combate.", "note_distance": "Distância primeiro: a maioria dos toques se vence com os pés.", "piste_slider": "Distância entre esgrimistas", "disclaimerText": "Apenas caderno e ajuda de planejamento. Esgrima com equipamento de proteção certificado, armas verificadas e supervisão pelas regras da sua federação; pare com dor ou falha de equipamento. A chance de vitória é heurística simples, não previsão."}, "es": {"subtitle": "Lee el combate tocado a tocado: distancia, acciones de hoja y qué probar después.", "hero": "Duelo en la pista", "inputs": "Tus datos", "calculate": "Calcular", "demo": "Cargar demo", "result": "Resultado", "notes": "Notas", "disclaimer": "Límites honestos y seguridad", "footer": "ARA 1763 · local y privado · 127.0.0.1:17630 · ningún dato sale de esta máquina", "error": "Revisa los datos e inténtalo de nuevo.", "language": "Idioma", "title": "Fencing Bout Notebook", "in_target": "Tocados objetivo", "in_scoreYou": "Tu marcador", "in_scoreOpponent": "Marcador rival", "in_attacks": "Ataques intentados", "in_landedAttacks": "Ataques que tocaron", "in_parries": "Paradas intentadas", "in_landedParries": "Tocados de parada-respuesta", "in_ripostes": "Respuestas intentadas", "in_landedRipostes": "Respuestas que tocaron", "m_left": "Tocados que necesitas", "m_win": "Probabilidad % (heurística)", "m_eff": "Eficiencia de hoja %", "m_tempo": "Lectura de ritmo", "r_neededOpp": "Tocados que necesita el rival", "r_best": "Mejor acción hasta ahora", "r_distance": "Clave de distancia", "r_recommendation": "Próxima táctica", "act_attack": "Ataque directo", "act_parry": "Parada – respuesta", "act_riposte": "Respuesta / contratiempo", "act_none": "Ninguna acción puntuó aún", "dist_close": "Puntúas cerca: mantén la medida corta", "dist_long": "Prepara con juego de pies, termina desde distancia de fondo", "dist_reset": "Reajusta la distancia tras cada frase", "rec_press": "Por delante: presiona con acciones simples, evita dobles", "rec_chase": "Por detrás: cambia el ritmo e invita el ataque", "rec_level": "Empate: gana el próximo tocado con tu mejor acción", "rec_done": "Combate decidido: registra lo que funcionó", "h_action": "Acción", "h_tried": "Intentadas", "h_landed": "Puntuaron", "h_rate": "Tasa %", "note_mask": "Revisa máscara, guante y arma antes de cada combate.", "note_distance": "Distancia primero: la mayoría de tocados se gana con los pies.", "piste_slider": "Distancia entre esgrimistas", "disclaimerText": "Solo cuaderno y ayuda de planificación. Esgrime con protección certificada, armas revisadas y supervisión según tu federación; detente con dolor o fallo de equipo. La probabilidad es una heurística simple, no una predicción."}};
var FIELDS = [{"id": "target", "type": "number"}, {"id": "scoreYou", "type": "number"}, {"id": "scoreOpponent", "type": "number"}, {"id": "attacks", "type": "number"}, {"id": "landedAttacks", "type": "number"}, {"id": "parries", "type": "number"}, {"id": "landedParries", "type": "number"}, {"id": "ripostes", "type": "number"}, {"id": "landedRipostes", "type": "number"}];
var lang = localStorage.getItem("ara1763-lang") || "en";
if (!I18N[lang]) lang = "en";
var last = null;
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function val(v){ v = String(v); return v.charAt(0) === "@" ? t(v.slice(1)) : v; }
function esc(s){ return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;"); }
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(function(el){ el.textContent = t(el.dataset.i18n); });
  document.querySelectorAll(".langs button").forEach(function(b){ b.classList.toggle("on", b.dataset.lang === lang); });
  if (last) render(last);
}
document.querySelectorAll(".langs button").forEach(function(b){ b.onclick = function(){
  lang = b.dataset.lang; localStorage.setItem("ara1763-lang", lang); applyLang();
}; });
function render(d){
  last = d;
  document.getElementById("metrics").innerHTML = d.metrics.map(function(m){
    return '<div class="metric"><b>' + esc(val(m.v)) + '</b><span>' + esc(t("m_" + m.k)) + '</span></div>';
  }).join("");
  document.getElementById("rows").innerHTML = "<table>" + d.rows.map(function(r){
    return "<tr><td>" + esc(t("r_" + r.k)) + "</td><td>" + esc(val(r.v)) + "</td></tr>";
  }).join("") + "</table>";
  if (d.table && d.table.rows.length) {
    document.getElementById("tableWrap").innerHTML = "<table><tr>" +
      d.table.headers.map(function(h){ return "<th>" + esc(t("h_" + h)) + "</th>"; }).join("") + "</tr>" +
      d.table.rows.map(function(row){ return "<tr>" + row.map(function(c){ return "<td>" + esc(val(c)) + "</td>"; }).join("") + "</tr>"; }).join("") +
      "</table>";
  } else document.getElementById("tableWrap").innerHTML = "";
  document.getElementById("notes").innerHTML = (d.notes || []).map(function(k){
    return "<li>" + esc(t(k)) + "</li>";
  }).join("");
  var values = d.hero.values, labels = d.hero.labels;
  var mx = Math.max.apply(null, values.concat([1]));
  var bw = 700 / Math.max(values.length, 1);
  var bars = values.map(function(v, i){
    var h = 18 + (v / mx) * 170, x = i * bw + 8, w = bw - 16;
    return '<rect x="' + x + '" y="' + (218 - h) + '" width="' + w + '" height="' + h + '" rx="9" fill="#f472b6" opacity="' + (0.45 + 0.5 * v / mx) + '"/>' +
      '<text x="' + (x + w / 2) + '" y="' + (208 - h) + '" fill="#eef2f8" font-size="15" font-weight="700" text-anchor="middle">' + v + '</text>' +
      '<text x="' + (x + w / 2) + '" y="240" fill="#9fb0c3" font-size="13" text-anchor="middle">' + esc(labels[i]) + '</text>';
  }).join("");
  document.getElementById("hero").innerHTML = '<svg class="bars" viewBox="0 0 700 252">' + bars + "</svg>";
}
function loadDemo(){ fetch("/api/demo").then(function(r){ return r.json(); }).then(render); }
document.getElementById("demoBtn").onclick = loadDemo;
document.getElementById("form").onsubmit = function(e){
  e.preventDefault();
  var body = {}, safety = {}, hasSafety = false;
  FIELDS.forEach(function(f){
    var el = document.getElementById("f_" + f.id);
    if (f.type === "number") body[f.id] = parseFloat(el.value);
    else if (f.type === "checkbox") { safety[f.id] = el.checked; hasSafety = true; }
    else if (f.type === "textarea") { try { body[f.id] = JSON.parse(el.value); } catch (err) { body[f.id] = []; } }
    else body[f.id] = el.value;
  });
  if (hasSafety) body.safety = safety;
  fetch("/api/analyze", {method:"POST", headers:{"Content-Type":"application/json"}, body:JSON.stringify(body)})
    .then(function(r){ if (!r.ok) throw new Error("bad"); return r.json(); })
    .then(render)
    .catch(function(){ document.getElementById("rows").innerHTML = "<p>" + esc(t("error")) + "</p>"; });
};
var pr=document.getElementById("pisteRange");function pisteMove(){var d=+pr.value;document.getElementById("pisteVal").textContent=d+" cm";var off=Math.min(42,d/8);document.getElementById("fencerA").style.left=(50-off)+"%";document.getElementById("fencerB").style.left=(50+off)+"%";}
pr.oninput=pisteMove;pisteMove();
applyLang(); loadDemo();
</script></body></html>
"####;

pub fn health_json() -> String {
    "{\"ok\":true,\"agente\":\"ara1763\",\"porta\":17630}".to_string()
}

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/analyze") => {
            if body.trim_start().starts_with('{') {
                let bout = parse_input(body);
                (200, "application/json", report_json(&bout, &analyze(&bout)))
            } else {
                (400, "application/json", "{\"error\":\"invalid JSON\"}".to_string())
            }
        }
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17630")?;
    println!("ARA 1763 Fencing Bout Notebook at http://127.0.0.1:17630/");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let got = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..got]).to_string();
                let mut parts = req.split_whitespace();
                let method = parts.next().unwrap_or("GET").to_string();
                let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                let (code, ctype, payload) = handle(&method, &path, &body);
                let resp = format!(
                    "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    code, ctype, payload.len(), payload);
                let _ = s.write_all(resp.as_bytes());
            });
        }
    }
    Ok(())
}
