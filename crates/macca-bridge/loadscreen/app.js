"use strict";
// L'écran de chargement par défaut de Macca : le titre animé, une phrase en plusieurs langues, la barre de
// chargement, d'après les messages du jeu ({ type: "loadingLog", code, … }, avec la langue) ; son avancée, de 0 à 1,
// vient du pont ({ type: "loadingProgress", fraction }).

// Les langues de la phrase, tour à tour, après celle du joueur.
const ROUND = ["fr", "en", "de", "es", "it", "pt", "tr", "ja", "th"];
const ORDER = ["game", "connecting", "downloading", "resources", "home", "session", "player", "world", "scripts", "waiting", "spawn"];

// La langue du joueur, celle de son lanceur ; en anglais si nos textes ne l'ont pas.
function known(tag) {
  const base = tag.split("-")[0];
  if (base === "zh") return /hant|tw|hk|mo/i.test(tag) ? "zh-Hant" : "zh-Hans";
  return TEXTS[tag] ? tag : TEXTS[base] ? base : base === "no" ? "nb" : "en";
}
let language = known(navigator.language || "en");
let current = null;
let stepSince = performance.now();
let goal = 0;
let shown = 0;

const unit = (value, name, digits = 0) => new Intl.NumberFormat(language, { style: "unit", unit: name, minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value);

// La même unité pour les deux tailles : celle du tout.
function sizes(received, total) {
  const [power, name] = total >= 1000 * 1048576 ? [1073741824, "gigabyte"] : [1048576, "megabyte"];
  return [received, total].map((bytes) => unit(Number(bytes) / power, name, 1));
}

// --- Le temps qui reste à un long téléchargement ------------------------------------------------------------------
const SEEN_MS = 12000;
let seen = [];
let left = "";
let leftSince = -Infinity;

// La vitesse des douze dernières secondes. Rien au début, ni pour les vingt dernières secondes ; redit toutes les deux secondes, pas plus.
function timeLeft(received, total, now) {
  if (seen.length && received < seen[seen.length - 1].received) seen = [];
  seen.push({ now, received });
  while (now - seen[0].now > SEEN_MS) seen.shift();
  const span = now - seen[0].now;
  if (now - leftSince < 2000) return left;
  const seconds = ((total - received) * span) / (received - seen[0].received) / 1000;
  leftSince = now;
  left = "";
  if (span >= 4000 && Number.isFinite(seconds) && seconds >= 20) {
    left = ` · ${seconds < 90 ? unit(Math.ceil(seconds / 10) * 10, "second") : unit(Math.ceil(seconds / 60), "minute")}`;
  }
  return left;
}

// --- La phrase qui change ---------------------------------------------------------------------------------------
const tagline = document.getElementById("tagline");
let order = [];
let next = 0;

function say(code) {
  tagline.textContent = TEXTS[code].tagline;
  tagline.lang = code;
}

function nextTagline() {
  tagline.classList.add("out");
  setTimeout(() => {
    say(order[next % order.length]);
    next += 1;
    tagline.classList.remove("out");
  }, 600);
}

// --- Ce qui se charge et la barre -----------------------------------------------------------------------------
const stepText = document.getElementById("step");
const percentText = document.getElementById("percent");
const fill = document.getElementById("fill");
const footer = document.querySelector("footer");

function speak(tag) {
  language = known(tag);
  document.documentElement.lang = language;
  document.documentElement.dir = language === "ar" ? "rtl" : "ltr";
  order = [language, ...ROUND.filter((l) => l !== language)];
  say(language);
  next = 1;
}

function step(m) {
  const text = TEXTS[language][m.code];
  if (m.code === "downloading") {
    const [r, t] = sizes(m.received, m.total);
    return text.replace("{r}", r).replace("{t}", t) + timeLeft(Number(m.received), Number(m.total), performance.now());
  }
  if (m.code === "waiting") return m.text || text;
  return text.replace("{a}", m.address).replace("{n}", m.count);
}

// Les ressources arrivent pendant que le jeu démarre encore : dites trois secondes, puis le jeu reprend la ligne.
const RECEIVED_MS = 3000;
let told = null;

function showStep() {
  if (!current) return;
  const received = current.code === "resources" && performance.now() - stepSince > RECEIVED_MS;
  const now = received ? "game" : current;
  if (now === told) return;
  told = now;
  stepText.textContent = received ? TEXTS[language].game : step(current);
}

// Chaque chiffre garde la même place : le nombre ne tremble pas quand il change.
let counted = "";

function count(text) {
  if (text === counted) return;
  counted = text;
  percentText.replaceChildren(...[...text].map((c) => {
    if (!/\d/.test(c)) return c;
    const digit = document.createElement("i");
    digit.textContent = c;
    return digit;
  }));
}

// Le serveur fait patienter : rien n'avance, la barre ne le prétend pas. Le temps passé remplace le pourcentage.
function tickWait(now) {
  const s = Math.floor((now - stepSince) / 1000);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

function tickProgress(now) {
  const held = current !== null && current.code === "waiting";
  footer.classList.toggle("held", held);
  showStep();
  let text;
  if (held) {
    text = tickWait(now);
  } else {
    if (goal > shown) shown += (goal - shown) * 0.06;
    fill.style.width = `${shown.toFixed(2)}%`;
    text = new Intl.NumberFormat(language, { style: "percent" }).format(Math.min(99, Math.floor(shown)) / 100);
  }
  count(text);
}

window.addEventListener("message", (e) => {
  const m = e.data;
  if (!m) return;
  if (typeof m.language === "string" && known(m.language) !== language) speak(m.language);
  // À zéro tant que la fenêtre du jeu attend la préparation des shaders : la barre y revient d'un coup.
  if (m.type === "loadingProgress" && Number.isFinite(m.fraction)) {
    goal = m.fraction * 100;
    if (goal === 0) shown = 0;
  }
  if (m.type === "loadingLog" && ORDER.includes(m.code)) {
    // Le texte ne revient jamais à une étape passée ; le téléchargement se met à jour sur place.
    if (!current || ORDER.indexOf(m.code) >= ORDER.indexOf(current.code)) {
      if (!current || m.code !== current.code) stepSince = performance.now();
      current = m;
    }
  }
  showStep();
});

// --- Les particules autour du titre -----------------------------------------------------------------------------
const canvas = document.getElementById("particles");
const context = canvas.getContext("2d");
const COUNT = 150;
const particles = [];
let width = 0;
let height = 0;

function resize() {
  const box = canvas.getBoundingClientRect();
  const ratio = window.devicePixelRatio || 1;
  width = Math.max(1, Math.round(box.width * ratio));
  height = Math.max(1, Math.round(box.height * ratio));
  canvas.width = width;
  canvas.height = height;
}

// Une particule part du bord du titre et s'en écarte un peu, puis s'éteint et renaît.
function born(p, anywhere) {
  p.angle = Math.random() * Math.PI * 2;
  p.distance = 0.55 + Math.random() * 0.35;
  p.reach = 1.05 + Math.random() * 0.3;
  if (anywhere) p.distance += Math.random() * (p.reach - p.distance);
  p.speed = 0.036 + Math.random() * 0.072;
  p.drift = (Math.random() - 0.5) * 0.09;
  p.size = 0.6 + Math.random() * 1.8;
  p.pink = Math.random() < 0.28;
  p.phase = Math.random() * Math.PI * 2;
  return p;
}

for (let i = 0; i < COUNT; i++) particles.push(born({}, true));

// Trente fois par seconde : ce mouvement est lent, et le jeu a besoin du processeur pendant qu'il charge.
const DRAWN_MS = 1000 / 31;
let drawn = 0;

function drawParticles(now) {
  if (now - drawn < DRAWN_MS) return;
  const seconds = Math.min(0.1, (now - drawn) / 1000);
  drawn = now;
  context.clearRect(0, 0, width, height);
  const cx = width / 2;
  const cy = height * 0.48;
  const rx = width * 0.42;
  const ry = height * 0.4;
  const scale = width / 1280;
  for (const p of particles) {
    p.distance += p.speed * seconds;
    p.angle += p.drift * seconds;
    if (p.distance > p.reach) born(p, false);
    const life = 1 - (p.distance - 0.55) / (p.reach - 0.55);
    const twinkle = 0.55 + 0.45 * Math.sin(now / 420 + p.phase);
    const alpha = Math.max(0, Math.min(1, life * 1.4)) * twinkle;
    const x = cx + Math.cos(p.angle) * rx * p.distance;
    const y = cy + Math.sin(p.angle) * ry * p.distance;
    context.fillStyle = p.pink ? `rgb(253 138 180 / ${alpha.toFixed(3)})` : `rgb(243 241 246 / ${(alpha * 0.7).toFixed(3)})`;
    context.beginPath();
    context.arc(x, y, p.size * scale * (p.pink ? 1.25 : 1), 0, Math.PI * 2);
    context.fill();
  }
}

function frame(now) {
  drawParticles(now);
  tickProgress(now);
  requestAnimationFrame(frame);
}

speak(language);
setInterval(nextTagline, 3600);
resize();
window.addEventListener("resize", resize);
requestAnimationFrame(frame);
