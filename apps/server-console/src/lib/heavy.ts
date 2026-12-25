// Ce qui mérite un coup d'œil. Les mêmes seuils que `resmon` : le quart du budget d'un battement en moyenne, ou le budget entier en une fois.
import type { Numbers, Resource } from './types';
import { millis, percent } from './format';
import { say } from './texts';

export const BUDGET = 10_000;
export const MEAN = 2_500;
/** Une ressource qui envoie le tiers de tout, si ce tout compte : 256 Ko par seconde. */
const TALKS = 1 / 3;
const TALKS_FROM = 256 * 1024;

export const total = (n?: Numbers) => (n ? n.sent.resources + n.sent.game + n.sent.files : 0);
const talks = (r: Resource, n?: Numbers) => total(n) > 0 && r.sent > TALKS_FROM && r.sent > TALKS * total(n);

/** Pourquoi elle mérite un coup d'œil, en quelques mots ; rien si tout va bien. */
export function reasons(r: Resource, n?: Numbers): string[] {
  const out: string[] = [];
  if (r.state === 'failed') out.push(say('why_failed'));
  if (r.mean > MEAN) out.push(say('why_slow', millis(r.mean)));
  else if (r.longest > BUDGET) out.push(say('why_peak', millis(r.longest)));
  if (talks(r, n)) out.push(say('why_talks', percent(r.sent / total(n))));
  if (r.errors) out.push(say('why_errors', r.errors));
  return out;
}

/** Son poids, pour ranger : combien de fois elle atteint son seuil, au pire. */
export function weight(r: Resource, n?: Numbers): number {
  return Math.max(r.mean / MEAN, r.longest / BUDGET, r.sent / Math.max(TALKS_FROM, TALKS * total(n)));
}
