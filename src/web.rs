//! Trilingual page (EN default, PT/ES, localStorage).
pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1327</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:#04140d;color:#f5f0e8}
:root{--accent:#3ddc97;--accent2:#059669;--panel:#08241a}
.wrap{max-width:1120px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{font-size:clamp(28px,5vw,52px);margin:8px 0}.sub{color:#d8cfc0;max-width:720px}
.pill{border:1px solid var(--accent);border-radius:999px;padding:6px 12px;color:var(--accent)}
.langs{display:flex;gap:8px;flex-wrap:wrap}button{cursor:pointer;border-radius:999px;border:1px solid var(--accent);background:transparent;color:inherit;padding:9px 16px;font-weight:700}
button.on,button.primary{background:linear-gradient(135deg,var(--accent),var(--accent2));color:#111;border:0}
.card{background:color-mix(in srgb,var(--panel) 88%,transparent);border:1px solid #ffffff22;border-radius:22px;padding:20px;backdrop-filter:blur(10px)}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}.stat b{font-size:34px;color:var(--accent);display:block}
textarea{width:100%;min-height:130px;border-radius:14px;background:#0008;color:#fff;border:1px solid #ffffff33;padding:12px}
pre{overflow:auto;background:#0009;border-radius:14px;padding:14px;max-height:420px}
.item{display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px;padding:10px 0;border-bottom:1px solid #ffffff1c}
.bar{height:8px;background:#ffffff1c;border-radius:99px;overflow:hidden}.bar i{display:block;height:100%;background:linear-gradient(90deg,var(--accent),var(--accent2))}
@media(max-width:760px){.layout{grid-template-columns:1fr!important}.hero{width:auto!important}}
.hero{border-radius:24px;padding:22px;background:radial-gradient(circle at 30% 50%,transparent 0 34px,var(--accent) 35px 38px,transparent 39px),radial-gradient(circle at 70% 50%,transparent 0 34px,var(--accent) 35px 38px,transparent 39px),var(--panel);font-size:64px;text-align:center;font-family:monospace}.layout{display:grid;grid-template-columns:1fr 340px;gap:18px}
</style></head><body><div class="wrap">
<header><span class="pill" data-i18n="health"></span><nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="layout"><section class="card"><div class="hero">◎</div>
<h2 data-i18n="how"></h2><p data-i18n="howText"></p><p class="pill" data-i18n="privacy"></p>
<p><button class="primary" id="demoBtn" data-i18n="demo"></button></p>
<label data-i18n="inputLabel"></label><textarea id="input" spellcheck="false"></textarea>
<p><button id="runBtn" data-i18n="run"></button></p><p id="msg"></p></section>
<section class="card"><h2 data-i18n="summary"></h2><div class="stats" id="stats"></div>
<h2 data-i18n="items"></h2><div id="items"></div>
<h2 data-i18n="result"></h2><pre id="out">{}</pre></section></div>
<footer><p data-i18n="footer"></p></footer></div>
<script>
const I18N={"en": {"title": "ARA 1327 · Traditional Music Archive", "subtitle": "A tape recorder that preserves traditional music records and metadata.", "demo": "Load offline demo", "run": "Run with my JSON", "inputLabel": "Your JSON input (empty = demo input)", "result": "Result", "summary": "Summary", "items": "Highlights", "health": "Local only · 127.0.0.1:13270", "footer": "Local and private. No network, no telemetry, zero dependencies. Fictional demo data, reference date 2026-12-17.", "langLabel": "Language", "loading": "Working locally…", "error": "Could not process that JSON. Check the example format.", "score": "score", "privacy": "Your data never leaves this machine.", "how": "How it works", "howText": "Paste JSON in the example format, or leave it empty to reuse the deterministic offline demo input. The same core powers the CLI, the API and this page."}, "pt": {"title": "ARA 1327 · Arquivo de Música Tradicional", "subtitle": "Um gravador de fita que preserva registros e metadados de música tradicional.", "demo": "Carregar demo offline", "run": "Executar com meu JSON", "inputLabel": "Seu JSON de entrada (vazio = entrada da demo)", "result": "Resultado", "summary": "Resumo", "items": "Destaques", "health": "Somente local · 127.0.0.1:13270", "footer": "Local e privado. Sem rede, sem telemetria, zero dependências. Dados fictícios da demo, data de referência 2026-12-17.", "langLabel": "Idioma", "loading": "Trabalhando localmente…", "error": "Não foi possível processar esse JSON. Confira o formato do exemplo.", "score": "pontuação", "privacy": "Seus dados nunca saem desta máquina.", "how": "Como funciona", "howText": "Cole um JSON no formato do exemplo ou deixe vazio para reutilizar a entrada determinística da demo offline. O mesmo núcleo alimenta a CLI, a API e esta página."}, "es": {"title": "ARA 1327 · Archivo de Música Tradicional", "subtitle": "Una grabadora de cinta que preserva registros y metadatos de música tradicional.", "demo": "Cargar demo sin conexión", "run": "Ejecutar con mi JSON", "inputLabel": "Tu JSON de entrada (vacío = entrada de la demo)", "result": "Resultado", "summary": "Resumen", "items": "Destacados", "health": "Solo local · 127.0.0.1:13270", "footer": "Local y privado. Sin red, sin telemetría, cero dependencias. Datos ficticios de la demo, fecha de referencia 2026-12-17.", "langLabel": "Idioma", "loading": "Trabajando localmente…", "error": "No se pudo procesar ese JSON. Revisa el formato del ejemplo.", "score": "puntuación", "privacy": "Tus datos nunca salen de esta máquina.", "how": "Cómo funciona", "howText": "Pega un JSON en el formato del ejemplo o déjalo vacío para reutilizar la entrada determinista de la demo sin conexión. El mismo núcleo alimenta la CLI, la API y esta página."}};let lang=localStorage.getItem("ara1327-lang")||"en";if(!I18N[lang])lang="en";let last=null;
function t(k){return I18N[lang][k]||k}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;document.title=t("title");
document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=t(e.dataset.i18n));
document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));if(last)render(last)}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1327-lang",lang);apply()});
function render(d){last=d;const s=d.summary||{};document.getElementById("stats").innerHTML=Object.entries(s).map(([k,v])=>'<div class="stat"><b>'+v+'</b><span>'+k+'</span></div>').join("");
document.getElementById("items").innerHTML=(d.items||[]).map(i=>'<div class="item"><span><strong>'+i.name+'</strong><br>'+i.detail+'</span><span>'+t("score")+': '+i.score+'</span></div><div class="bar"><i style="width:'+Math.max(0,Math.min(100,i.score))+'%"></i></div>').join("");
document.getElementById("out").textContent=JSON.stringify(d,null,2)}
async function loadDemo(){document.getElementById("msg").textContent=t("loading");const r=await fetch("/api/demo");render(await r.json());document.getElementById("msg").textContent=""}
document.getElementById("demoBtn").onclick=()=>loadDemo().catch(()=>document.getElementById("msg").textContent=t("error"));
document.getElementById("runBtn").onclick=async()=>{try{const txt=document.getElementById("input").value.trim();
const body=txt?JSON.parse(txt):(last&&last.input);const r=await fetch("/api/audit",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
if(!r.ok)throw new Error("bad");render(await r.json());document.getElementById("msg").textContent=""}catch(e){document.getElementById("msg").textContent=t("error")}};
apply();loadDemo().catch(()=>{});
</script></body></html>"#;
