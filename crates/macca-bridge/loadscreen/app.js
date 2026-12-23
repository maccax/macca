"use strict";
// L'écran de chargement par défaut de Macca : le titre animé, une phrase en plusieurs langues, la barre de
// chargement, d'après les messages du jeu ({ type: "loadingLog", code, … }, avec la langue) ; son avancée, de 0 à 1,
// vient du pont ({ type: "loadingProgress", fraction }).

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

// Ce qui se charge.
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
const ORDER = ["game", "connecting", "downloading", "resources", "home", "session", "player", "world", "scripts", "waiting", "spawn"];

// La langue du joueur, celle de son lanceur : la phrase commence par elle ; les étapes s'écrivent en anglais si elles ne l'ont pas.
let player = (navigator.language || "en").slice(0, 2);
let language = STEPS[player] ? player : "en";
let current = null;
let stepSince = performance.now();
let goal = 0;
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
  const first = TAGLINES[player] ? player : "en";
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
const footer = document.querySelector("footer");

// Les ressources arrivent pendant que le jeu démarre encore : dites trois secondes, puis le jeu reprend la ligne.
const RECEIVED_MS = 3000;

function showStep() {
  const texts = STEPS[language] || STEPS.en;
  const received = current !== null && current.code === "resources" && performance.now() - stepSince > RECEIVED_MS;
  const text = current ? texts[received ? "game" : current.code](current) : "";
  if (stepText.textContent !== text) stepText.textContent = text;
}

// Le serveur fait patienter : rien n'avance, la barre ne le prétend pas. Le temps passé remplace le pourcentage.
function tickWait(now) {
  const s = Math.floor((now - stepSince) / 1000);
  percentText.textContent = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

function tickProgress(now) {
  const held = current !== null && current.code === "waiting";
  footer.classList.toggle("held", held);
  if (held) return tickWait(now);
  showStep();
  if (goal > shown) shown += (goal - shown) * 0.06;
  const p = Math.min(99, Math.floor(shown));
  fill.style.width = `${shown.toFixed(2)}%`;
  percentText.textContent = language === "fr" ? `${p} %` : `${p}%`;
}

window.addEventListener("message", (e) => {
  const m = e.data;
  if (!m) return;
  if (typeof m.language === "string" && m.language !== player) {
    player = m.language;
    language = STEPS[player] ? player : "en";
    document.documentElement.lang = language;
    taglineOrder();
  }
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
