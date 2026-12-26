"use strict";
// One sign that changes its words: from near to the radio, nothing blinks. The Lua decides what to show (modules/voice/cl_voice.lua).

const ICONS = {
  mic: '<path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2M12 19v3"/>',
  radio: '<path d="M4.9 16.1C1 12.2 1 5.8 4.9 1.9"/><path d="M7.8 4.7a6.14 6.14 0 0 0-.8 7.5"/><circle cx="12" cy="9" r="2"/><path d="M16.2 4.8c2 2 2.26 5.11.8 7.47"/><path d="M19.1 1.9a9.96 9.96 0 0 1 0 14.1"/><path d="M9.5 18h5M8 22l4-11 4 11"/>',
  off: '<path d="M2 2l20 20"/><path d="M18.89 13.23A7.12 7.12 0 0 0 19 12v-2"/><path d="M5 10v2a7 7 0 0 0 12 5"/><path d="M15 9.34V5a3 3 0 0 0-5.68-1.33"/><path d="M9 9v3a3 3 0 0 0 5.12 2.12"/><path d="M12 19v3"/>',
};
// Five bars, never all as high: a voice, not a gauge.
const SHAPE = [0.55, 0.8, 1, 0.7, 0.88];
const $ = (id) => document.getElementById(id);
const bars = [...$("bars").children];

// The words of the language of the player, or the English ones.
function texts(tag) {
  const base = String(tag || "").split("-")[0];
  return VOICE_TEXTS[tag] || VOICE_TEXTS[base === "no" ? "nb" : base] || VOICE_TEXTS.en;
}

function level(l) {
  bars.forEach((b, i) => { b.style.transform = `scaleY(${Math.max(0.18, Math.sqrt(l) * SHAPE[i]).toFixed(2)})`; });
}

function show(m) {
  const say = texts(m.language);
  const live = m.kind === "speaking" || m.kind === "radio", refused = m.kind === "forbidden" || m.kind === "missing";
  $("voice").dir = say === VOICE_TEXTS.ar ? "rtl" : "ltr";
  $("tile").innerHTML = `<svg viewBox="0 0 24 24">${refused ? ICONS.off : m.kind === "radio" ? ICONS.radio : ICONS.mic}</svg>`;
  $("what").textContent = say[m.kind] || "";
  $("more").textContent = refused ? say.where : (m.kind === "radio" ? say.near : say.heard).replace("{m}", m.metres);
  $("voice").classList.toggle("live", live);
  level(0);
  $("voice").classList.add("on");
}

window.addEventListener("message", (e) => {
  const m = e.data || {};
  if (m.action === "show") show(m);
  else if (m.action === "hide") $("voice").classList.remove("on");
  else if (m.action === "level") level(m.level);
});
