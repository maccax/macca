// Authors : Macca
// Date    : 2026-12-23
// Desc    : an example in JavaScript, on the client: 'car <model>' brings a car, 'follow' counts the metres you travel

RegisterCommand('car', async (_source, [model = 'akane']) => {
  if (!IsModelAVehicle(model)) return console.log(`"${model}" is not a vehicle`);
  const me = PlayerPedId();
  // A position: an array of three numbers, which also reads as x, y, z.
  const { x, y, z } = GetEntityCoords(me);
  // The game takes several frames to create a car: `await` waits for it, and stops nothing else.
  const car = await CreateVehicle(model, [x + 3, y, z], GetEntityHeading(me), true);
  if (!car) return;
  SetPedIntoVehicle(me, car, -1);
  emitNet('macca-example-javascript:car', model);
});

onNet('macca-example-javascript:count', (count) => console.log(`${count} cars brought since the server started`));

let walk;
RegisterCommand('follow', () => {
  if (walk) {
    clearInterval(walk.id);
    console.log(`${walk.metres.toFixed(0)} m travelled`);
    walk = undefined;
    return;
  }
  const here = () => GetEntityCoords(PlayerPedId());
  walk = { metres: 0, last: here() };
  // Four times a second is enough: keep a loop at every frame for what you draw.
  walk.id = setInterval(() => {
    const now = here();
    walk.metres += now.distance(walk.last);
    walk.last = now;
  }, 250);
});
