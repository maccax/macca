// Authors : Macca
// Date    : 2026-12-23
// Desc    : example in TypeScript, on the server: keeps the list of the garage and counts how many times each car was taken

import type { Car } from '../messages';

const resource = GetCurrentResourceName();
const cars: Car[] = [
  { model: 'akane', name: 'Akane', taken: 0 },
  { model: 'banshee', name: 'Banshee', taken: 0 },
  { model: 'buffalo6', name: 'Buffalo', taken: 0 },
  { model: 'bobcatxl', name: 'Bobcat XL', taken: 0 },
];

onNet(`${resource}:ready`, () => emitNet(`${resource}:cars`, source, cars));

// The server does not trust the client: only a car of the garage counts.
onNet(`${resource}:taken`, (model: unknown) => {
  const car = cars.find((c) => c.model === model);
  if (!car) return;
  car.taken++;
  emitNet(`${resource}:cars`, -1, cars);
});
