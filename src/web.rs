//! Trilingual page for ARA 1431 (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1431 — Terraforming Sandbox</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#052e22,transparent),radial-gradient(820px 520px at 112% 112%,#052e22,transparent),#07090f;color:#f1f5f9}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e2e8f0;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#34d399,#a3e635);color:#0b0f16}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;letter-spacing:-.02em}.sub{color:#cbd5e1;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:1fr 1.1fr;gap:18px;margin-top:22px}@media(max-width:880px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:26px;padding:22px;backdrop-filter:blur(14px);min-width:0}
h2{margin:2px 0 14px;font-size:19px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(132px,1fr));gap:12px}
.kpi{background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.11);border-radius:20px;padding:14px;min-width:0}
.kpi b{font-size:clamp(20px,3vw,29px);display:block;color:#34d399;overflow-wrap:anywhere}
.kpi span{color:#a8b6c8;font-size:11px;text-transform:uppercase;letter-spacing:.07em}
.fld{display:block;margin:13px 0}.fld>span:first-child{display:block;color:#cbd5e1;font-size:13px;margin-bottom:6px}
.fldrow{display:flex;gap:10px;align-items:center;flex-wrap:wrap}
input[type=range]{flex:1 1 150px;accent-color:#34d399;min-width:120px}
input[type=number]{width:104px;border-radius:12px;border:1px solid rgba(255,255,255,.2);background:#0b101c;color:#f1f5f9;padding:9px 10px}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#34d399,#a3e635);color:#0b0f16;cursor:pointer;margin:10px 8px 0 0}
.btn.ghost{background:rgba(255,255,255,.09);color:#f1f5f9;border:1px solid rgba(255,255,255,.2)}
.verdict{margin-top:16px;padding:15px 18px;border-radius:18px;background:linear-gradient(90deg,#052e22,rgba(255,255,255,.05));border:1px solid #34d399;line-height:1.5}
.row{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:11px 14px;border-radius:15px;background:rgba(255,255,255,.055);margin-top:8px}
.note{color:#9fb0c3;font-size:14px;line-height:1.55;margin-top:16px}

</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1431</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2>
<svg viewBox="0 0 640 380" style="width:100%;height:auto" role="img">
<circle cx="320" cy="86" r="46" fill="rgba(52,211,153,.18)" stroke="#34d399" stroke-width="4"/>
<path d="M282 70 Q320 52 356 74 Q330 96 296 92 Q278 84 282 70" fill="#34d399" opacity=".55"/>
<g font="700 15px system-ui" fill="#d1fae5" text-anchor="middle">
<circle cx="130" cy="262" r="74" fill="rgba(255,255,255,.05)" stroke="#334155" stroke-width="13"/>
<path d="M78 314 A74 74 0 0 1 182 210" fill="none" stroke="#34d399" stroke-width="13" stroke-linecap="round"/>
<line x1="130" y1="262" x2="168" y2="226" stroke="#f1f5f9" stroke-width="6" stroke-linecap="round"/>
<text x="130" y="362">TEMP</text>
<circle cx="320" cy="262" r="74" fill="rgba(255,255,255,.05)" stroke="#334155" stroke-width="13"/>
<path d="M268 314 A74 74 0 0 1 352 196" fill="none" stroke="#a3e635" stroke-width="13" stroke-linecap="round"/>
<line x1="320" y1="262" x2="346" y2="216" stroke="#f1f5f9" stroke-width="6" stroke-linecap="round"/>
<text x="320" y="362">PRESSURE</text>
<circle cx="510" cy="262" r="74" fill="rgba(255,255,255,.05)" stroke="#334155" stroke-width="13"/>
<path d="M458 314 A74 74 0 0 1 492 192" fill="none" stroke="#2dd4bf" stroke-width="13" stroke-linecap="round"/>
<line x1="510" y1="262" x2="524" y2="210" stroke="#f1f5f9" stroke-width="6" stroke-linecap="round"/>
<text x="510" y="362">TIME</text></g></svg>
<p class="note" data-i18n="herohint"></p></section>
<section class="card"><h2 data-i18n="controls"></h2>
<label class="fld"><span data-i18n="f_start_temp_k"></span><span class="fldrow"><input type="range" id="r_start_temp_k" min="180" max="300" step="1" value="240"><input type="number" id="n_start_temp_k" min="180" max="300" step="1" value="240"></span></label>
<label class="fld"><span data-i18n="f_target_temp_k"></span><span class="fldrow"><input type="range" id="r_target_temp_k" min="240" max="320" step="1" value="282"><input type="number" id="n_target_temp_k" min="240" max="320" step="1" value="282"></span></label>
<label class="fld"><span data-i18n="f_pressure_kpa"></span><span class="fldrow"><input type="range" id="r_pressure_kpa" min="0" max="120" step="1" value="6"><input type="number" id="n_pressure_kpa" min="0" max="120" step="1" value="6"></span></label>
<label class="fld"><span data-i18n="f_ghg_k_century"></span><span class="fldrow"><input type="range" id="r_ghg_k_century" min="0" max="12" step="0.1" value="3.4"><input type="number" id="n_ghg_k_century" min="0" max="12" step="0.1" value="3.4"></span></label>
<label class="fld"><span data-i18n="f_albedo_k_century"></span><span class="fldrow"><input type="range" id="r_albedo_k_century" min="0" max="6" step="0.1" value="0.8"><input type="number" id="n_albedo_k_century" min="0" max="6" step="0.1" value="0.8"></span></label>
<label class="fld"><span data-i18n="f_pressure_gain"></span><span class="fldrow"><input type="range" id="r_pressure_gain" min="0" max="10" step="0.1" value="2.5"><input type="number" id="n_pressure_gain" min="0" max="10" step="0.1" value="2.5"></span></label>
<label class="fld"><span data-i18n="f_max_centuries"></span><span class="fldrow"><input type="range" id="r_max_centuries" min="1" max="200" step="1" value="60"><input type="number" id="n_max_centuries" min="1" max="200" step="1" value="60"></span></label>

<button class="btn" id="run" data-i18n="run"></button><button class="btn ghost" id="demobtn" data-i18n="demobtn"></button>
<p id="msg" class="note"></p></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="results"></h2>
<div class="kpis">
<div class="kpi"><span data-i18n="m_centuries"></span><b id="k_centuries">–</b></div>
<div class="kpi"><span data-i18n="m_years"></span><b id="k_years">–</b></div>
<div class="kpi"><span data-i18n="m_final_temp"></span><b id="k_final_temp">–</b></div>
<div class="kpi"><span data-i18n="m_final_pressure"></span><b id="k_final_pressure">–</b></div>
<div class="kpi"><span data-i18n="m_warming"></span><b id="k_warming">–</b></div>
<div class="kpi"><span data-i18n="m_gap_left"></span><b id="k_gap_left">–</b></div>
</div>
<div class="verdict" id="verdict"></div>
<h2 style="margin-top:20px" data-i18n="rows"></h2><div id="rows"></div></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "Terraforming Sandbox", "subtitle": "Turn the climate dials of a cold planet — greenhouse gases, albedo, pressure — and watch how many centuries the warming takes. Honest about the millennia involved.", "hero": "Planet climate dials", "herohint": "Three dials, one planet: temperature, pressure and time. Terraforming is measured in centuries, not product cycles.", "controls": "Climate levers", "run": "Simulate centuries", "demobtn": "Load demo", "results": "Scenario outcome", "rows": "Milestones", "ok": "Simulation updated.", "err": "Invalid values — check the ranges.", "f_start_temp_k": "Starting temperature (K)", "f_target_temp_k": "Target temperature (K)", "f_pressure_kpa": "Starting pressure (kPa)", "f_ghg_k_century": "Greenhouse warming (K/century)", "f_albedo_k_century": "Albedo darkening (K/century)", "f_pressure_gain": "Pressure gain (kPa/century)", "f_max_centuries": "Simulation horizon (centuries)", "m_centuries": "Centuries to target", "m_years": "Years to target", "m_final_temp": "Final temp K", "m_final_pressure": "Final pressure kPa", "m_warming": "Warming K/century", "m_gap_left": "Gap left K", "v_reached": "Verdict: target reached inside the horizon — still a multi-century engineering project, not a plan.", "v_slow": "Verdict: warming, but the target lies beyond the horizon. The honest timescale is millennia.", "v_stalled": "Verdict: stalled — with no warming lever, the planet stays cold forever.", "limits": "Honest limits: a toy one-box climate with diminishing returns, not a planetary climate model. Real terraforming faces unknown feedbacks, resource limits and ethics, and any real proposal needs peer-reviewed planetary science — this sandbox only teaches timescales."}, "pt": {"title": "Caixa de Areia de Terraformação", "subtitle": "Gire os mostradores climáticos de um planeta frio — gases de efeito estufa, albedo, pressão — e veja quantos séculos o aquecimento leva. Honesto sobre os milênios envolvidos.", "hero": "Mostradores climáticos do planeta", "herohint": "Três mostradores, um planeta: temperatura, pressão e tempo. Terraformação se mede em séculos, não em ciclos de produto.", "controls": "Alavancas climáticas", "run": "Simular séculos", "demobtn": "Carregar demo", "results": "Resultado do cenário", "rows": "Marcos", "ok": "Simulação atualizada.", "err": "Valores inválidos — confira os intervalos.", "f_start_temp_k": "Temperatura inicial (K)", "f_target_temp_k": "Temperatura-alvo (K)", "f_pressure_kpa": "Pressão inicial (kPa)", "f_ghg_k_century": "Aquecimento por gases (K/século)", "f_albedo_k_century": "Escurecimento do albedo (K/século)", "f_pressure_gain": "Ganho de pressão (kPa/século)", "f_max_centuries": "Horizonte da simulação (séculos)", "m_centuries": "Séculos até o alvo", "m_years": "Anos até o alvo", "m_final_temp": "Temp. final K", "m_final_pressure": "Pressão final kPa", "m_warming": "Aquecimento K/século", "m_gap_left": "Lacuna restante K", "v_reached": "Veredito: alvo atingido dentro do horizonte — ainda um projeto de engenharia de vários séculos, não um plano.", "v_slow": "Veredito: aquecendo, mas o alvo está além do horizonte. A escala honesta é de milênios.", "v_stalled": "Veredito: travado — sem alavanca de aquecimento, o planeta fica frio para sempre.", "limits": "Limites honestos: clima de brinquedo de uma caixa só, com retornos decrescentes, não um modelo climático planetário. Terraformação real enfrenta retroalimentações desconhecidas, limites de recursos e ética, e qualquer proposta real exige ciência planetária revisada por pares — esta caixa de areia só ensina escalas de tempo."}, "es": {"title": "Caja de Arena de Terraformación", "subtitle": "Gira los diales climáticos de un planeta frío — gases de efecto invernadero, albedo, presión — y mira cuántos siglos tarda el calentamiento. Honesto sobre los milenios implicados.", "hero": "Diales climáticos del planeta", "herohint": "Tres diales, un planeta: temperatura, presión y tiempo. La terraformación se mide en siglos, no en ciclos de producto.", "controls": "Palancas climáticas", "run": "Simular siglos", "demobtn": "Cargar demo", "results": "Resultado del escenario", "rows": "Hitos", "ok": "Simulación actualizada.", "err": "Valores no válidos — revisa los rangos.", "f_start_temp_k": "Temperatura inicial (K)", "f_target_temp_k": "Temperatura objetivo (K)", "f_pressure_kpa": "Presión inicial (kPa)", "f_ghg_k_century": "Calentamiento por gases (K/siglo)", "f_albedo_k_century": "Oscurecimiento del albedo (K/siglo)", "f_pressure_gain": "Ganancia de presión (kPa/siglo)", "f_max_centuries": "Horizonte de simulación (siglos)", "m_centuries": "Siglos hasta el objetivo", "m_years": "Años hasta el objetivo", "m_final_temp": "Temp. final K", "m_final_pressure": "Presión final kPa", "m_warming": "Calentamiento K/siglo", "m_gap_left": "Brecha restante K", "v_reached": "Veredicto: objetivo alcanzado dentro del horizonte — sigue siendo un proyecto de ingeniería de varios siglos, no un plan.", "v_slow": "Veredicto: calentándose, pero el objetivo queda más allá del horizonte. La escala honesta es de milenios.", "v_stalled": "Veredicto: estancado — sin palanca de calentamiento, el planeta permanece frío para siempre.", "limits": "Límites honestos: un clima de juguete de una sola caja, con rendimientos decrecientes, no un modelo climático planetario. La terraformación real enfrenta retroalimentaciones desconocidas, límites de recursos y ética, y cualquier propuesta real exige ciencia planetaria revisada por pares — esta caja de arena solo enseña escalas de tiempo."}};
const FIELDS=["start_temp_k", "target_temp_k", "pressure_kpa", "ghg_k_century", "albedo_k_century", "pressure_gain", "max_centuries"],METRICS=["centuries", "years", "final_temp", "final_pressure", "warming", "gap_left"];
let lang=localStorage.getItem("ara1431-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(function(e){e.textContent=I18N[lang][e.dataset.i18n];});
 document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.dataset.lang===lang);});
 if(data)render();}
function render(){const t=I18N[lang];
 METRICS.forEach(function(m){const el=document.getElementById("k_"+m);if(el)el.textContent=(data.metrics[m]===undefined?"–":data.metrics[m]);});
 document.getElementById("verdict").textContent=t[data.verdict]||data.verdict;
 document.getElementById("rows").innerHTML=(data.rows||[]).map(function(r){
   return '<div class="row"><strong>'+r.label+'</strong><span>'+r.value+(r.cls?" · "+(t[r.cls]||r.cls):"")+'</span></div>';}).join("");
 if(window.onData)window.onData(data);}
FIELDS.forEach(function(id){const r=document.getElementById("r_"+id),n=document.getElementById("n_"+id);
 r.addEventListener("input",function(){n.value=r.value;});
 n.addEventListener("input",function(){r.value=n.value;});});
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.dataset.lang;localStorage.setItem("ara1431-lang",lang);apply();};});
document.getElementById("run").onclick=async function(){try{
 const body={};FIELDS.forEach(function(id){body[id]=parseFloat(document.getElementById("n_"+id).value);});
 const r=await fetch("/api/simulate",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
 if(!r.ok)throw 0;data=await r.json();render();document.getElementById("msg").textContent=I18N[lang].ok;
}catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("demobtn").onclick=function(){fetch("/api/demo").then(function(r){return r.json();}).then(function(d){data=d;render();});};

fetch("/api/demo").then(function(r){return r.json();}).then(function(d){data=d;apply();});
apply();
</script></body></html>
"##;
