"use strict";

const card = document.getElementById("card");
const input = document.getElementById("input");
const resource = GetParentResourceName();

// Calls the Lua (RegisterNUICallback): its answer comes in JSON, or as text.
function call(name, data) {
  return fetch(`https://${resource}/${name}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(data || {}),
  });
}

// What the Lua sends with SendNUIMessage.
window.addEventListener("message", (e) => {
  const m = e.data || {};
  if (m.action === "show") {
    document.getElementById("text").textContent = m.text;
    document.getElementById("count").textContent = m.count;
    card.classList.remove("hidden");
    input.focus();
    // The page answers the Lua, which sends back the time of the game.
    call("hello", { text: "page shown", n: m.count })
      .then((r) => r.json())
      .then((r) => {
        document.getElementById("reply").textContent = r.received ? `received, time of the game ${r.time} ms` : "?";
      })
      .catch((err) => {
        document.getElementById("reply").textContent = `failed: ${err}`;
      });
  } else if (m.action === "hide") {
    card.classList.add("hidden");
    input.blur();
  }
});

// Enter: the text goes to the Lua.
document.getElementById("form").addEventListener("submit", (e) => {
  e.preventDefault();
  if (input.value.trim()) call("say", { text: input.value });
  input.value = "";
});

// The button and the Escape key give the controls back to the game.
document.getElementById("close").addEventListener("click", () => call("close"));
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") call("close");
});

// A line that changes every second: the page only draws again when something changes.
setInterval(() => {
  document.getElementById("clock").textContent = new Date().toLocaleTimeString();
}, 1000);
