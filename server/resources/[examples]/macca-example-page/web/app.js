"use strict";

const card = document.getElementById("card");
const input = document.getElementById("input");
const resource = GetParentResourceName();

// Un rappel du Lua (RegisterNUICallback) : sa réponse en JSON, ou en texte.
function call(name, data) {
  return fetch(`https://${resource}/${name}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(data || {}),
  });
}

// Ce que le Lua envoie par SendNUIMessage.
window.addEventListener("message", (e) => {
  const m = e.data || {};
  if (m.action === "show") {
    document.getElementById("text").textContent = m.text;
    document.getElementById("count").textContent = m.count;
    card.classList.remove("hidden");
    input.focus();
    // La page répond au Lua, qui lui renvoie l'heure du jeu.
    call("hello", { text: "page montrée", n: m.count })
      .then((r) => r.json())
      .then((r) => {
        document.getElementById("reply").textContent = r.received ? `reçue, heure du jeu ${r.time} ms` : "?";
      })
      .catch((err) => {
        document.getElementById("reply").textContent = `échec : ${err}`;
      });
  } else if (m.action === "hide") {
    card.classList.add("hidden");
    input.blur();
  }
});

// Entrée : le texte part au Lua.
document.getElementById("form").addEventListener("submit", (e) => {
  e.preventDefault();
  if (input.value.trim()) call("say", { text: input.value });
  input.value = "";
});

// Le bouton et la touche Échap rendent la main au jeu.
document.getElementById("close").addEventListener("click", () => call("close"));
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") call("close");
});

// Une ligne qui change chaque seconde : la page se redessine en continu.
setInterval(() => {
  document.getElementById("clock").textContent = new Date().toLocaleTimeString("fr-FR");
}, 1000);
