"use strict";
(() => {
  // src/server/main.ts
  var resource = GetCurrentResourceName();
  var cars = [
    { model: "akane", name: "Akane", taken: 0 },
    { model: "banshee", name: "Banshee", taken: 0 },
    { model: "buffalo6", name: "Buffalo", taken: 0 },
    { model: "bobcatxl", name: "Bobcat XL", taken: 0 }
  ];
  onNet(`${resource}:ready`, () => emitNet(`${resource}:cars`, source, cars));
  onNet(`${resource}:taken`, (model) => {
    const car = cars.find((c) => c.model === model);
    if (!car) return;
    car.taken++;
    emitNet(`${resource}:cars`, -1, cars);
  });
})();
