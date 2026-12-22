// Authors : Macca
// Date    : 2026-12-23
// Desc    : exemple en JavaScript, côté serveur : compte les voitures sorties, et le dit à celui qui vient d'en sortir une

let count = 0;

onNet('macca-example-javascript:car', (model) => {
  // Le serveur ne croit pas le client : un modèle est un texte court.
  if (typeof model !== 'string' || model.length > 64) return;
  count++;
  console.log(`${GetPlayerName(source)} sort ${model}`);
  emitNet('macca-example-javascript:count', source, count);
});
