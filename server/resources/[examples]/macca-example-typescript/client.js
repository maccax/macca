"use strict";
(() => {
  // src/client/main.ts
  var resource = GetCurrentResourceName();
  var cars = [];
  var shown = false;
  var tell = (message) => SendNUIMessage(message);
  function answer(name, f) {
    RegisterNUICallback(name, async (question, cb) => cb(await f(question)));
  }
  function show(open) {
    shown = open;
    SetNuiFocus(open, open);
    tell(open ? { action: "open", cars } : { action: "close" });
  }
  RegisterCommand("garage", () => show(!shown));
  answer("ready", () => shown ? cars : null);
  answer("close", () => {
    show(false);
    return null;
  });
  answer("take", ({ model }) => {
    show(false);
    takeOut(model);
    return null;
  });
  async function takeOut(model) {
    const me = PlayerPedId();
    const { x, y, z } = GetEntityCoords(me);
    const car = await CreateVehicle(model, [x + 3, y, z], GetEntityHeading(me), true);
    if (!car) return;
    SetPedIntoVehicle(me, car, -1);
    emitNet(`${resource}:taken`, model);
  }
  onNet(`${resource}:cars`, (list) => {
    cars = list;
    if (shown) tell({ action: "cars", cars });
  });
  emitNet(`${resource}:ready`);
})();
