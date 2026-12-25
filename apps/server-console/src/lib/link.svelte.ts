// Ce que la page sait du serveur, et ce qu'elle lui demande. Tout arrive par un seul fil (`api/stream`, une ligne JSON par nouvelle) ; chaque geste part à part.
import { enter, forget, pass } from './door';
import type { Day, Deed, Line, Me, Numbers, Past, Player, Resource, Schedule, Status, Why } from './types';

/** Ce que la page garde : les lignes de la console, les gestes, et cinq minutes de mesures. */
const LINES_MAX = 2_000;
const DEEDS_MAX = 200;
const NUMBERS_MAX = 300;
/** Le serveur dit quelque chose au moins toutes les dix secondes ; au-delà, le fil est mort sans l'avoir dit. */
const SILENCE = 25_000;

interface All {
  me?: Me | null;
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
  /** Entré de loin, et plus le droit de l'être. */
  denied: false,
  me: null as Me | null,
  /** Le fil est coupé : la page montre ce qu'elle savait, et le dit. */
  lost: false,
  /** Quand le serveur n'a pas pris une demande, et si c'est faute d'en avoir le droit : la page le dit quelques secondes. */
  refused: { at: 0, right: false },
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

/** Cette page vient du lanceur, et regarde un serveur de loin : `http://s….localhost`. */
export const afar = location.hostname.endsWith('.localhost');
/** Ses droits, quand il en faut. */
export const commands = () => server.me?.commands ?? server.status.commands;
export const may = (command: string) => server.me?.commands.includes(command) ?? true;
export const mayQuit = () => server.me?.quit ?? true;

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

/** Un fil, jusqu'à ce qu'il casse. `gone` : plus aucun programme à cette adresse. */
async function listen(): Promise<'out' | 'denied' | 'lost' | 'gone'> {
  const end = new AbortController();
  let silence = 0;
  const heard = () => {
    clearTimeout(silence);
    silence = window.setTimeout(() => end.abort(), SILENCE);
  };
  let answer: Response | undefined;
  try {
    heard();
    answer = await fetch('./api/stream', { headers: pass(), cache: 'no-store', signal: end.signal });
    if (answer.status === 401) return 'out';
    if (answer.status === 403) return 'denied';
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
    return answer || end.signal.aborted ? 'lost' : 'gone';
  } finally {
    clearTimeout(silence);
  }
}

const real: Wire = {
  async open() {
    if (!(await enter())) return false;
    void (async () => {
      for (let wait = 500, gone = 0; ; wait = server.lost ? Math.min(wait * 2, 5_000) : 500) {
        const end = await listen();
        gone = end === 'gone' ? gone + 1 : 0;
        // De loin, le lanceur s'est fermé et le suivant aura une autre adresse : celle-ci ne répondra plus jamais.
        if (end === 'out' || end === 'denied' || (afar && gone > 3)) {
          if (end === 'out') forget();
          [server.out, server.denied] = [true, end === 'denied'];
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

export const ask = (what: Ask) => wire.ask(what).catch((e: Error) => void (server.refused = { at: Date.now(), right: e.message === '403' }));
export const report = (name: string) => wire.report(name);
