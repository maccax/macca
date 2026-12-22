// Authors : Macca
// Date    : 2026-12-23
// Desc    : exemple en JavaScript, côté client : « car <modèle> » sort une voiture, « follow » compte les mètres parcourus

RegisterCommand('car', async (_source, [model = 'akane']) => {
  if (!IsModelAVehicle(model)) return console.log(`« ${model} » n'est pas un véhicule`);
  const me = PlayerPedId();
  // Une place : un tableau de trois nombres, qui se lit aussi par x, y, z.
  const { x, y, z } = GetEntityCoords(me);
  // Le jeu met plusieurs images à créer une voiture : `await` l'attend, sans arrêter le reste.
  const car = await CreateVehicle(model, [x + 3, y, z], GetEntityHeading(me), true);
  if (!car) return;
  SetPedIntoVehicle(me, car, -1);
  emitNet('macca-example-javascript:car', model);
});

onNet('macca-example-javascript:count', (count) => console.log(`${count} voitures sorties depuis le démarrage du serveur`));

let walk;
RegisterCommand('follow', () => {
  if (walk) {
    clearInterval(walk.id);
    console.log(`${walk.metres.toFixed(0)} m parcourus`);
    walk = undefined;
    return;
  }
  const here = () => GetEntityCoords(PlayerPedId());
  walk = { metres: 0, last: here() };
  // Quatre fois par seconde suffit : une boucle à chaque image se garde pour ce qui se dessine.
  walk.id = setInterval(() => {
    const now = here();
    walk.metres += now.distance(walk.last);
    walk.last = now;
  }, 250);
});
