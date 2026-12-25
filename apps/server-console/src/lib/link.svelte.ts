// Ce que la page sait du serveur, et ce qu'elle lui demande. Tout arrive par un seul fil (`api/stream`, une ligne JSON par nouvelle) ; chaque geste part à part.
import { enter, forget, pass } from './door';
import type { Day, Deed, Line, Numbers, Past, Player, Resource, Schedule, Status, Why } from './types';

/** Ce que la page garde : les lignes de la console, les gestes, et cinq minutes de mesures. */
const LINES_MAX = 2_000;
const DEEDS_MAX = 200;
const NUMBERS_MAX = 300;
/** Le serveur dit quelque chose au moins toutes les dix secondes ; au-delà, le fil est mort sans l'avoir dit. */
const SILENCE = 25_000;

interface All {
  status: Status;
  numbers: Numbers[];
  day: Day;
  resources: Resource[];
  measuring: { resource: string; until: number } | null;
  /** Les derniers résultats, que retrouve une page rouverte. */
  whys?: Why[];
  lines: Line[];
  deeds: Deed[];
  players: Player[];
  schedule: Schedule;
}

export const server = $state({
  /** Pas entré, ou plus : la page dit comment faire. */
  out: false,
  /** Les premières nouvelles sont là : avant elles, la page n'a rien de vrai à montrer. */
  ready: false,
  /** Le fil est coupé : la page montre ce qu'elle savait, et le dit. */
  lost: false,
  /** Quand le serveur n'a pas pris une demande : la page le dit quelques secondes. */
  refused: 0,
  status: { name: '', version: '', state: 'starting', since: Date.now(), commands: [] } as Status,
  numbers: [] as Numbers[],
  day: { today: [], before: [] } as Day,
  resources: [] as Resource[],
  whys: {} as Record<string, Why>,
  /** La mesure en cours : sa ressource, et quand elle finit. */
  measuring: null as { resource: string; until: number } | null,
  lines: [] as Line[],
  deeds: [] as Deed[],
  players: [] as Player[],
  /** Ce qui est arrivé à un joueur, demandé quand on l'ouvre. */
  pasts: {} as Record<string, Past[]>,
  schedule: { hours: [] } as Schedule,
});

export const can = (what: NonNullable<Status['can']>[number]) => server.status.can?.includes(what) ?? false;

/** Il tourne, même mal : ses chiffres valent quelque chose. */
export const alive = () => server.status.state === 'running' || server.status.state === 'stuck';
/** Les chiffres de la dernière seconde ; rien quand il est arrêté. */
export const latest = () => (alive() ? server.numbers[server.numbers.length - 1] : undefined);

/** `all` : tout, à chaque connexion ; le reste, au fil de l'eau. */
export type News = { all: All } | { why: Why } | { numbers: Numbers } | { past: { macca: string; list: Past[] } } | Partial<Omit<All, 'numbers'>>;

export function told(n: News): void {
  if ('all' in n) {
    const { whys = [], ...all } = n.all;
    // Tout est là : c'est seulement maintenant que la page a retrouvé le serveur.
    Object.assign(server, all, { whys: Object.fromEntries(whys.map((w) => [w.resource, w])), lost: false, ready: true });
  } else if ('numbers' in n) server.numbers = [...server.numbers, n.numbers].slice(-NUMBERS_MAX);
  else if ('past' in n) server.pasts[n.past.macca] = n.past.list;
  else if ('why' in n) {
    server.whys[n.why.resource] = n.why;
    server.measuring = null;
  } else {
    const { lines, deeds, ...rest } = n;
    if (lines) server.lines = [...server.lines, ...lines].slice(-LINES_MAX);
    if (deeds) server.deeds = [...deeds, ...server.deeds].slice(0, DEEDS_MAX);
    Object.assign(server, rest);
    // Ceux d'avant l'arrêt ne valent rien pour le suivant.
    if (rest.status && !alive()) server.numbers = [];
  }
}

export type Ask =
  | { do: 'command'; line: string }
  | { do: 'restart' | 'stop' | 'start' | 'open_port' }
  | { do: 'why'; resource: string }
  | { do: 'past'; macca: string }
  | { do: 'warn' | 'kick' | 'ban' | 'unban'; macca: string; reason: string; hours?: number }
  | { do: 'announce'; text: string }
  | { do: 'schedule'; hours: string[] }
  | { do: 'skip' };

/** La façon de parler au serveur : le vrai, ou celui d'exemple. */
export interface Wire {
  /** Faux : il faut d'abord entrer. */
  open(): Promise<boolean>;
  ask(what: Ask): Promise<void>;
  /** Le texte d'un relevé de plantage. */
  report(name: string): Promise<string>;
}

/** Un fil, jusqu'à ce qu'il casse. */
async function listen(): Promise<'out' | 'lost'> {
  const end = new AbortController();
  let silence = 0;
  const heard = () => {
    clearTimeout(silence);
    silence = window.setTimeout(() => end.abort(), SILENCE);
  };
  try {
    heard();
    const answer = await fetch('./api/stream', { headers: pass(), cache: 'no-store', signal: end.signal });
    if (answer.status === 401) return 'out';
    if (!answer.ok || !answer.body) return 'lost';
    const reader = answer.body.pipeThrough(new TextDecoderStream()).getReader();
    let rest = '';
    for (;;) {
      const { done, value } = await reader.read();
      if (done) return 'lost';
      heard();
      const lines = (rest + value).split('\n');
      rest = lines.pop()!;
      for (const line of lines) if (line) told(JSON.parse(line) as News);
    }
  } catch {
    return 'lost';
  } finally {
    clearTimeout(silence);
  }
}

const real: Wire = {
  async open() {
    if (!(await enter())) return false;
    void (async () => {
      for (let wait = 500; ; wait = server.lost ? Math.min(wait * 2, 5_000) : 500) {
        if ((await listen()) === 'out') {
          forget();
          server.out = true;
          return;
        }
        server.lost = true;
        await new Promise((done) => setTimeout(done, wait));
      }
    })();
    return true;
  },
  async ask(what) {
    const answer = await fetch('./api/ask', { method: 'POST', headers: { ...pass(), 'Content-Type': 'application/json' }, body: JSON.stringify(what) });
    if (answer.status === 401) server.out = true;
    else if (!answer.ok) throw new Error(String(answer.status));
  },
  async report(name) {
    const answer = await fetch(`./api/report/${encodeURIComponent(name)}`, { headers: pass() });
    if (!answer.ok) throw new Error(String(answer.status));
    return answer.text();
  },
};

let wire = real;

export async function start(): Promise<void> {
  if (import.meta.env.MODE === 'demo') wire = (await import('../demo')).demo;
  server.out = !(await wire.open());
}

export const ask = (what: Ask) => wire.ask(what).catch(() => void (server.refused = Date.now()));
export const report = (name: string) => wire.report(name);
