// Quoi essayer, d'après ce que la mesure a trouvé. Rien d'inventé : chaque phrase tient à un nombre relevé, et un script sain n'en a aucune.
import { BUDGET, MEAN } from './heavy';
import { bytes, millis, rate } from './format';
import { say } from './texts';
import type { Why } from './types';

/** Les battements d'un serveur neuf, par seconde. */
const TICKS = 60;

export function advice(why: Why, players: number): string[] {
  // Du plus lourd au plus léger, comme la mesure les donne.
  const time = why.time.flatMap((t) => {
    if (t.each > BUDGET) return say('try_long', t.where, millis(t.each));
    // Une boucle qui prend à elle seule la moitié de ce qu'une ressource peut prendre sans gêner les autres.
    if (t.kind === 'thread' && t.rate >= 5 && t.rate * t.each > (MEAN * TICKS) / 2) return say('try_loop', t.where, rate(t.rate), millis(t.each));
    return [];
  });
  const network = why.sends.flatMap((s) => {
    if (s.bytes < 32 * 1024) return [];
    if (s.kind === 'state' && s.rate >= 2) return say('try_state', s.name, rate(s.rate));
    if (s.kind === 'event' && s.rate >= 1 && players > 1 && s.players >= players * 0.8) return say('try_everyone', s.name, rate(s.rate));
    const each = s.bytes / Math.max(s.rate * s.players, 1e-9);
    return each > 16 * 1024 ? say('try_big', s.name, bytes(each)) : [];
  });
  return [...time.slice(0, 2), ...network.slice(0, 2)];
}
