// Authors : Macca
// Date    : 2026-12-23
// Desc    : exemple en TypeScript, côté client : « garage » ouvre la page, la voiture choisie sort à côté du joueur

import type { Ask, Car, ToPage } from '../messages';

const resource = GetCurrentResourceName();
let cars: Car[] = [];
let shown = false;

const tell = (message: ToPage) => SendNUIMessage(message);

/** Répond à une demande de la page : `messages.ts` dit ce qu'elle envoie et ce qu'elle attend. */
function answer<K extends keyof Ask>(name: K, f: (question: Ask[K][0]) => Ask[K][1] | Promise<Ask[K][1]>) {
  RegisterNUICallback(name, async (question, cb) => cb(await f(question)));
}

function show(open: boolean) {
  shown = open;
  SetNuiFocus(open, open);
  tell(open ? { action: 'open', cars } : { action: 'close' });
}

RegisterCommand('garage', () => show(!shown));

// La page le demande en se chargeant : rechargée pendant qu'on l'écrit, elle retrouve ce qu'elle montrait.
answer('ready', () => (shown ? cars : null));

answer('close', () => {
  show(false);
  return null;
});

// La page a sa réponse tout de suite, sous 2 s au plus : la voiture, elle, met plusieurs images à arriver.
answer('take', ({ model }) => {
  show(false);
  takeOut(model);
  return null;
});

async function takeOut(model: string) {
  const me = PlayerPedId();
  const { x, y, z } = GetEntityCoords(me);
  const car = await CreateVehicle(model, [x + 3, y, z], GetEntityHeading(me), true);
  if (!car) return;
  SetPedIntoVehicle(me, car, -1);
  emitNet(`${resource}:taken`, model);
}

onNet(`${resource}:cars`, (list: Car[]) => {
  cars = list;
  if (shown) tell({ action: 'cars', cars });
});
emitNet(`${resource}:ready`);
