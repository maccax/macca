"use strict";
// Shows one thing at a time: a band at the top for everybody, a card for one player. The Lua decides what, for how long, and follows the key (modules/notices/cl_notices.lua).

const ICONS = {
  announce: '<path d="m3 11 18-5v12L3 14v-3z"/><path d="M11.6 16.8a3 3 0 1 1-5.8-1.6"/>',
  restart: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
  warning: '<path d="m21.7 18-8-14a2 2 0 0 0-3.4 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.7-3Z"/><path d="M12 9v4M12 17h.01"/>',
};
const FADE = 200;
let shown = null;

// The words of the language of the player, or the English ones.
function texts(tag) {
  const base = String(tag || "").split("-")[0];
  return NOTICE_TEXTS[tag] || NOTICE_TEXTS[base === "no" ? "nb" : base] || NOTICE_TEXTS.en;
}

// A text always goes in as text, never as HTML. Each one reads in its own direction.
function make(into, name, text, tag) {
  const e = document.createElement(tag || "div");
  e.className = name;
  if (text !== undefined) { e.textContent = text; e.dir = "auto"; }
  into.appendChild(e);
  return e;
}

function icon(into, kind) {
  make(into, "tile").innerHTML = `<svg viewBox="0 0 24 24">${ICONS[kind] || ICONS.announce}</svg>`;
}

function close() {
  if (!shown) return;
  const root = shown.root;
  shown = null;
  root.classList.remove("on");
  setTimeout(() => root.remove(), FADE);
}

// The key to hold, as the Lua gives it: the one this player chose, on the keyboard or on the pad.
function key(label, pad) {
  if (!shown || !shown.key) return;
  for (const e of shown.names) e.textContent = label || "";
  shown.key.classList.toggle("pad", !!pad && (label || "").length < 3);
}

function show(m) {
  close();
  const say = texts(m.language);
  const root = make(document.body, "notice");
  root.dir = say === NOTICE_TEXTS.ar ? "rtl" : "ltr";
  shown = { root, key: null };
  if (m.kind === "warning") {
    const card = make(root, "card"), top = make(card, "top");
    icon(top, m.kind);
    make(top, "title", say.warn);
    make(card, "why", m.text);
    const hold = make(card, "hold");
    shown.key = make(hold, "key");
    shown.names = [make(shown.key, "", "", "b"), make(shown.key, "", "", "i")];
    make(hold, "", say.hold);
    key(m.key, m.pad);
  } else {
    const band = make(root, "band");
    icon(band, m.kind);
    const words = make(band, "words");
    make(words, "label", say[m.kind] || say.announce);
    make(words, "said", m.kind === "restart" ? say.soon.replace("{t}", say["t" + m.minutes]) : m.text);
  }
  // Drawn once while transparent, then shown: it fades in instead of popping.
  root.getBoundingClientRect();
  root.classList.add("on");
}

// ms: how long is left to hold; 0, the key was released.
function hold(ms, label, pad) {
  if (!shown || !shown.key) return;
  key(label, pad);
  shown.key.style.setProperty("--hold", ms + "ms");
  shown.key.classList.toggle("held", ms > 0);
}

window.addEventListener("message", (e) => {
  const m = e.data || {};
  if (m.action === "show") show(m);
  else if (m.action === "close") close();
  else if (m.action === "hold") hold(m.ms, m.key, m.pad);
});
