"use strict";
// L'écran de chargement par défaut de Macca : le titre animé, une phrase en plusieurs langues, la barre de
// chargement, d'après les messages du jeu ({ type: "loadingLog", code, … }, avec la langue).

// La phrase sous le titre, dans chaque langue, tour à tour.
const TAGLINES = {
  fr: "Votre ville vous attend",
  en: "Your city awaits",
  de: "Deine Stadt wartet auf dich",
  es: "Tu ciudad te espera",
  it: "La tua città ti aspetta",
  pt: "Sua cidade espera por você",
  tr: "Şehrin seni bekliyor",
  ja: "あなたの街が待っている",
  th: "เมืองของคุณรอคุณอยู่",
};

// Ce qui se charge, et où en est la barre au début de chaque étape (en %).
const STEPS = {
  fr: {
    connecting: (m) => `Connexion à ${m.address}`,
    downloading: (m) => `Téléchargement des ressources : ${size(m.received)} sur ${size(m.total)}`,
    resources: (m) => `${m.count} ressource${m.count > 1 ? "s" : ""} reçue${m.count > 1 ? "s" : ""}`,
    game: () => "Démarrage du jeu",
    home: () => "Appuyez sur Entrée pour continuer (A à la manette)",
    session: () => "Chargement de la partie",
    player: () => "Création du personnage",
    world: () => "Chargement du monde",
    scripts: () => "Démarrage des ressources du serveur",
    waiting: (m) => m.text || "Le serveur vous fait patienter",
    spawn: () => "Arrivée sur le serveur",
  },
  en: {
    connecting: (m) => `Connecting to ${m.address}`,
    downloading: (m) => `Downloading resources: ${size(m.received)} of ${size(m.total)}`,
    resources: (m) => `${m.count} resource${m.count > 1 ? "s" : ""} received`,
    game: () => "Starting the game",
    home: () => "Press Enter to continue (A on a controller)",
    session: () => "Loading the session",
    player: () => "Creating the character",
    world: () => "Loading the world",
    scripts: () => "Starting the server's resources",
    waiting: (m) => m.text || "The server asks you to wait",
    spawn: () => "Joining the server",
  },
};
const PROGRESS = { game: 2, connecting: 4, downloading: 6, resources: 30, home: 34, session: 40, player: 62, world: 76, scripts: 88, waiting: 94, spawn: 94 };
const ORDER = ["game", "connecting", "downloading", "resources", "home", "session", "player", "world", "scripts", "waiting", "spawn"];

let language = (navigator.language || "en").slice(0, 2) === "fr" ? "fr" : "en";
let current = null;
let stepSince = performance.now();
let shown = 0;

function size(bytes) {
  const n = (Number(bytes) / 1048576).toFixed(1);
  return language === "fr" ? `${n.replace(".", ",")} Mo` : `${n} MB`;
}

// --- La phrase qui change ---------------------------------------------------------------------------------------
const tagline = document.getElementById("tagline");
let order = Object.keys(TAGLINES);
let next = 0;

function taglineOrder() {
  const first = TAGLINES[language] ? language : "en";
  order = [first, ...Object.keys(TAGLINES).filter((l) => l !== first)];
}

function nextTagline() {
  tagline.classList.add("out");
  setTimeout(() => {
    const lang = order[next % order.length];
    next += 1;
    tagline.textContent = TAGLINES[lang];
    tagline.lang = lang;
    tagline.classList.remove("out");
  }, 600);
}

taglineOrder();
tagline.textContent = TAGLINES[order[0]];
next = 1;
setInterval(nextTagline, 3600);

// --- Ce qui se charge et la barre -----------------------------------------------------------------------------
const stepText = document.getElementById("step");
const percentText = document.getElementById("percent");
const fill = document.getElementById("fill");

// La cible de la barre : le début de l'étape, puis vers la suivante sans jamais l'atteindre.
function target(now) {
  if (!current) return 0;
  const base = PROGRESS[current.code] ?? 0;
  if (current.code === "downloading" && current.total > 0) {
    return base + (PROGRESS.resources - base) * Math.min(1, current.received / current.total);
  }
  const later = ORDER.slice(ORDER.indexOf(current.code) + 1).map((c) => PROGRESS[c]).find((p) => p > base) ?? 99;
  const t = (now - stepSince) / 1000;
  return base + (later - base) * 0.85 * (1 - Math.exp(-t / 10));
}

function showStep() {
  const texts = STEPS[language] || STEPS.en;
  const text = current && texts[current.code];
  stepText.textContent = text ? text(current) : "";
}

// Pendant la préparation des shaders, la fenêtre du jeu attend hors de l'écran : la barre reste à 0, puis remonte
// de 0 à l'avancée quand elle s'ouvre.
const REFILL_MS = 2500;
let waiting = false;
let refillFrom = 0;

function tickProgress(now) {
  const goal = target(now);
  if (waiting) shown = 0;
  else if (now < refillFrom + REFILL_MS) shown = Math.max(shown, (goal * (now - refillFrom)) / REFILL_MS);
  else if (goal > shown) shown += (goal - shown) * 0.06;
  const p = Math.min(99, Math.floor(shown));
  fill.style.width = `${shown.toFixed(2)}%`;
  percentText.textContent = language === "fr" ? `${p} %` : `${p}%`;
}

window.addEventListener("message", (e) => {
  const m = e.data;
  if (!m) return;
  if ((m.language === "fr" || m.language === "en") && m.language !== language) {
    language = m.language;
    document.documentElement.lang = language;
    taglineOrder();
  }
  // La fenêtre du jeu s'ouvre après la préparation des shaders : la barre repart de 0 jusqu'à l'avancée.
  if (m.type === "gameWindowHidden") {
    waiting = true;
    shown = 0;
  }
  if (m.type === "gameWindowShown") {
    waiting = false;
    shown = 0;
    refillFrom = performance.now();
  }
  if (m.type === "loadingLog" && typeof m.code === "string" && m.code in PROGRESS) {
    // Une étape ne fait jamais reculer la barre ; le téléchargement se met à jour sur place.
    if (!current || m.code === current.code || PROGRESS[m.code] >= (PROGRESS[current.code] ?? 0)) {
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
  p.speed = 0.0006 + Math.random() * 0.0012;
  p.drift = (Math.random() - 0.5) * 0.0015;
  p.size = 0.6 + Math.random() * 1.8;
  p.pink = Math.random() < 0.28;
  p.phase = Math.random() * Math.PI * 2;
  return p;
}

for (let i = 0; i < COUNT; i++) particles.push(born({}, true));

function drawParticles(now) {
  context.clearRect(0, 0, width, height);
  const cx = width / 2;
  const cy = height * 0.48;
  const rx = width * 0.42;
  const ry = height * 0.4;
  const scale = width / 1400;
  for (const p of particles) {
    p.distance += p.speed;
    p.angle += p.drift;
    if (p.distance > p.reach) born(p, false);
    const life = 1 - (p.distance - 0.55) / (p.reach - 0.55);
    const twinkle = 0.55 + 0.45 * Math.sin(now / 420 + p.phase);
    const alpha = Math.max(0, Math.min(1, life * 1.4)) * twinkle;
    const x = cx + Math.cos(p.angle) * rx * p.distance;
    const y = cy + Math.sin(p.angle) * ry * p.distance;
    const r = p.size * scale;
    if (p.pink) {
      // Un reflet rose : un halo léger, puis le point.
      context.fillStyle = `rgba(250, 90, 150, ${(alpha * 0.25).toFixed(3)})`;
      context.beginPath();
      context.arc(x, y, r * 3.2, 0, Math.PI * 2);
      context.fill();
      context.fillStyle = `rgba(255, 160, 200, ${alpha.toFixed(3)})`;
    } else {
      context.fillStyle = `rgba(255, 255, 255, ${(alpha * 0.7).toFixed(3)})`;
    }
    context.beginPath();
    context.arc(x, y, r, 0, Math.PI * 2);
    context.fill();
  }
}

function frame(now) {
  drawParticles(now);
  tickProgress(now);
  requestAnimationFrame(frame);
}

resize();
window.addEventListener("resize", resize);
showStep();
requestAnimationFrame(frame);
