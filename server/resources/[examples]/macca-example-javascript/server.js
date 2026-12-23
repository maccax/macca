// Authors : Macca
// Date    : 2026-12-23
// Desc    : an example in JavaScript, on the server: counts the cars, and tells the player who just brought one

let count = 0;

onNet('macca-example-javascript:car', (model) => {
  // The server does not trust the client: a model is a short text.
  if (typeof model !== 'string' || model.length > 64) return;
  count++;
  console.log(`${GetPlayerName(source)} brings ${model}`);
  emitNet('macca-example-javascript:count', source, count);
});
