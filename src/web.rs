pub const PAGE: &str = r####"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1467 — Young Astronomers</title><style>
*{box-sizing:border-box}body{margin:0;font-family:Inter,system-ui,sans-serif;background:#070b16;color:#eef4ff;min-height:100vh}
.wrap{max-width:1120px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;justify-content:space-between;align-items:center}
.pill{border:1px solid #fbbf2466;background:#ffffff12;border-radius:999px;padding:7px 13px;color:#fbbf24;font-weight:700}
.lang button{background:#ffffff14;color:#fff;border:1px solid #ffffff2a;border-radius:999px;padding:8px 13px;cursor:pointer} .lang button.on{background:#fbbf24;color:#071018;font-weight:800}
.hero{margin:24px 0;padding:30px;border-radius:30px;background:radial-gradient(circle at 82% 18%,#fbbf2455,transparent 34%),linear-gradient(135deg,#101a33,#0a1022);border:1px solid #ffffff1f;box-shadow:0 24px 70px #0008;overflow:hidden;position:relative}
h1{font-size:clamp(2.2rem,6vw,4.6rem);line-height:.95;margin:.25em 0} .sub{color:#c7d4ee;max-width:680px;font-size:1.08rem}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,250px),1fr));gap:16px} .card{background:#ffffff0d;border:1px solid #ffffff1c;border-radius:24px;padding:20px;backdrop-filter:blur(12px)}
.big{font-size:2.6rem;font-weight:900;color:#fbbf24} button.run{background:#fbbf24;color:#071018;border:0;border-radius:999px;padding:13px 20px;font-weight:900;cursor:pointer}
pre{white-space:pre-wrap;word-break:break-word;background:#04070f;border-radius:18px;padding:16px;max-height:420px;overflow:auto} .muted{color:#aebdd8}
.rocket{position:absolute;right:70px;top:18px;font-size:7rem;transform:rotate(18deg);filter:drop-shadow(0 18px 24px #0009)}.table{height:14px;border-radius:99px;background:linear-gradient(90deg,#fbbf24,#fff3);margin-top:18px;max-width:520px}</style></head><body><div class="wrap">
<header><span class="pill">ARA 1467 · 127.0.0.1:14670</span><nav class="lang" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="hero"><div class="rocket" aria-hidden="true">🚀</div><div class="table" aria-hidden="true"></div><p class="pill" data-i="kicker"></p><h1 data-i="title"></h1><p class="sub" data-i="subtitle"></p>
<p><button class="run" id="run" data-i="run"></button></p><p class="muted" data-i="privacy"></p></section>
<section class="grid"><article class="card"><div class="big" id="score">—</div><h2 data-i="result"></h2><p class="muted" data-i="resultHint"></p></article>
<article class="card"><h2 data-i="how"></h2><p data-i="howText"></p></article>
<article class="card"><h2 data-i="limits"></h2><p data-i="limitsText"></p></article></section>
<section class="card" style="margin-top:16px"><h2 data-i="output"></h2><pre id="out">…</pre></section></div>
<script>
const I18N={
 en:{"kicker": "ARA 1467 · local-first", "title": "Young Astronomers", "subtitle": "Safe first nights under the stars, planned like a paper-rocket launch.", "run": "Run deterministic demo", "privacy": "Runs only on this machine. No account, no cloud, no telemetry.", "result": "Headline result", "resultHint": "Computed locally from the fixed offline demo data.", "how": "How it works", "howText": "Tell it the youngest age, minutes, sky and table materials; it sequences safe activities with timings and safety rules.", "limits": "Honest limits", "limitsText": "A planning aid with fixed demo data — verify real-world details with qualified people and official sources before acting.", "output": "Demo output (JSON)"},
 pt:{"kicker": "ARA 1467 · local e privado", "title": "Young Astronomers", "subtitle": "Primeiras noites seguras sob as estrelas, planejadas como um lançamento de foguete de papel.", "run": "Executar demonstração determinística", "privacy": "Roda só nesta máquina. Sem conta, sem nuvem, sem telemetria.", "result": "Resultado principal", "resultHint": "Calculado localmente a partir dos dados fixos da demonstração offline.", "how": "Como funciona", "howText": "Informe menor idade, minutos, céu e materiais da mesa; ele sequencia atividades seguras com tempos e regras de segurança.", "limits": "Limites honestos", "limitsText": "Ajuda de planejamento com dados fixos de demonstração — confira detalhes do mundo real com pessoas qualificadas e fontes oficiais antes de agir.", "output": "Saída da demonstração (JSON)"},
 es:{"kicker": "ARA 1467 · local y privado", "title": "Young Astronomers", "subtitle": "Primeras noches seguras bajo las estrellas, planificadas como un lanzamiento de cohete de papel.", "run": "Ejecutar demostración determinista", "privacy": "Funciona solo en esta máquina. Sin cuenta, sin nube, sin telemetría.", "result": "Resultado principal", "resultHint": "Calculado localmente a partir de los datos fijos de la demostración sin conexión.", "how": "Cómo funciona", "howText": "Indica la edad menor, minutos, cielo y materiales; secuencia actividades seguras con tiempos y reglas de seguridad.", "limits": "Límites honestos", "limitsText": "Ayuda de planificación con datos fijos de demostración: verifica los detalles del mundo real con personas cualificadas y fuentes oficiales antes de actuar.", "output": "Salida de la demostración (JSON)"},
};
let lang=localStorage.getItem("ara1467-lang")||"en"; if(!I18N[lang])lang="en";
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;document.querySelectorAll("[data-i]").forEach(e=>e.textContent=I18N[lang][e.dataset.i]);
document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1467-lang",lang);apply();});
async function run(){const r=await fetch("/api/demo");const d=await r.json();document.getElementById("out").textContent=JSON.stringify(d,null,2);
document.getElementById("score").textContent=d.headline??d.score??"✓";}
document.getElementById("run").onclick=run;apply();run();
</script></body></html>"####;
