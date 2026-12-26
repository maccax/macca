// Les nombres tels qu'on les lit : trois chiffres utiles, l'unité qui convient, dans la langue de la page.
import { language, say } from './texts';

const NARROW = '\u00a0';

/** Fabriquer un formateur coûte bien plus que s'en servir : un par forme, gardé. */
const kept = new Map<string, Intl.NumberFormat>();
function written(n: number, digits: number, style: 'decimal' | 'percent'): string {
  let format = kept.get(style + digits);
  if (!format) kept.set(style + digits, (format = new Intl.NumberFormat(language, { style, minimumFractionDigits: digits, maximumFractionDigits: digits })));
  return format.format(n);
}
const minute = { hour: '2-digit', minute: '2-digit', hour12: false } as const;
const [toMinute, toSecond, elsewhere, shortDay, longDay] = [minute, { ...minute, second: '2-digit' }, { ...minute, timeZone: 'UTC' }, { day: 'numeric', month: 'short' }, { weekday: 'long', day: 'numeric', month: 'long' }].map(
  (form) => new Intl.DateTimeFormat(language, form as Intl.DateTimeFormatOptions),
);

export function number(n: number, digits = 0): string {
  return written(n, digits, 'decimal');
}

/** 5,12 ; 48,3 ; 812 */
function three(n: number): string {
  return number(n, n >= 99.95 || Number.isInteger(n) ? 0 : n >= 9.995 ? 1 : 2);
}

export function percent(share: number, digits = 0): string {
  return written(share, digits, 'percent');
}

export function millis(us: number): string {
  if (us < 5) return `0${NARROW}ms`;
  return `${number(us / 1000, us < 99_500 ? (us < 9_950 ? 2 : 1) : 0)}${NARROW}ms`;
}

export function bytes(n: number): string {
  const units = [say('b'), say('kb'), say('mb'), say('gb')];
  let i = 0;
  while (n >= 1000 && i < units.length - 1) {
    n /= 1024;
    i += 1;
  }
  return `${i === 0 ? number(n) : i === 1 && n >= 10 ? number(n) : three(n)}${NARROW}${units[i]}`;
}

/** Combien de fois par seconde : 0,2 ; 3 ; 20. */
export function rate(n: number): string {
  return number(n, n < 9.95 && Math.abs(n - Math.round(n)) > 0.04 ? 1 : 0);
}

export function clock(at: number, seconds = false): string {
  return (seconds ? toSecond : toMinute).format(at);
}

/** L'heure qu'il est là-bas à ce moment : la machine du serveur est peut-être dans un autre pays. */
export function clockAt(at: number, offset = -new Date(at).getTimezoneOffset()): string {
  return elsewhere.format(at + offset * 60_000);
}

/** jeudi 25 décembre */
export function day(at: number): string {
  return longDay.format(at);
}

/** Le jour, seulement quand ce n'est pas aujourd'hui. */
export function when(at: number): string {
  if (new Date(at).toDateString() === new Date().toDateString()) return clock(at);
  return `${shortDay.format(at)} ${clock(at)}`;
}

/** Qui l'a décidé, par son nom : l'identifiant prouvé qui le suit se lit en passant dessus. */
export function signed(by: string): string {
  if (by === 'console') return say('by_machine');
  return by === 'server' ? 'Macca' : by.replace(/ \((identifier\.|player )[^)]*\)$/, '');
}

/** 3 j 4 h ; 12 min ; 40 s : deux unités au plus. */
export function since(at: number, now: number): string {
  const s = Math.max(0, Math.round((now - at) / 1000));
  const parts: [number, string][] = [
    [Math.floor(s / 86_400), say('d')],
    [Math.floor(s / 3600) % 24, say('h')],
    [Math.floor(s / 60) % 60, say('min')],
    [s % 60, say('s')],
  ];
  const first = parts.findIndex(([n]) => n > 0);
  if (first < 0) return `0${NARROW}${say('s')}`;
  return parts
    .slice(first, first + (first >= 2 ? 1 : 2))
    .filter(([n]) => n > 0)
    .map(([n, unit]) => `${n}${NARROW}${unit}`)
    .join(' ');
}
