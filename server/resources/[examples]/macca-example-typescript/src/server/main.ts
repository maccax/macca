// Authors : Macca
// Date    : 2026-12-23
// Desc    : exemple en TypeScript, côté serveur : tient la liste du garage et compte les sorties

import type { Car } from '../messages';

const resource = GetCurrentResourceName();
const cars: Car[] = [
  { model: 'akane', name: 'Akane', taken: 0 },
  { model: 'banshee', name: 'Banshee', taken: 0 },
  { model: 'buffalo6', name: 'Buffalo', taken: 0 },
  { model: 'bobcatxl', name: 'Bobcat XL', taken: 0 },
];

onNet(`${resource}:ready`, () => emitNet(`${resource}:cars`, source, cars));

// Le serveur ne croit pas le client : seule une voiture du garage compte.
onNet(`${resource}:taken`, (model: unknown) => {
  const car = cars.find((c) => c.model === model);
  if (!car) return;
  car.taken++;
  emitNet(`${resource}:cars`, -1, cars);
});
