// Ce que la page sait du serveur, et ce qu'elle lui demande. Tout arrive par un seul fil (`api/stream`, une ligne JSON par nouvelle) ; chaque geste part à part.
import { enter, forget, pass } from './door';
import type { Day, Deed, Found, Line, Me, Numbers, One, Past, Player, Resource, Schedule, Status, Why } from './types';

/** Ce que la page garde : les lignes de la console, les gestes, et cinq minutes de mesures. */
const LINES_MAX = 2_000;
/** Parmi elles, les erreurs qui restent quand les lignes ordinaires ont défilé, comme chez le serveur (`room.rs`). */
const ERRORS_MAX = 200;
const DEEDS_MAX = 200;
/** Parmi eux, les mots de passe faux : un inconnu ne chasse pas du journal ce qu'ont fait les administrateurs. */
const WRONG_MAX = 20;
const NUMBERS_MAX = 300;
/** Le serveur dit quelque chose au moins toutes les dix secondes ; au-delà, le fil est mort sans l'avoir dit. */
const SILENCE = 25_000;
/** Un onglet que personne ne regarde depuis ce temps lâche le fil : le serveur ne mesure plus rien pour lui. Il le reprend dès qu'on y revient. Pas de loin : sans page, le tunnel du lanceur se ferme pour de bon. */
const HIDDEN = 60_000;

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
  /** Les joueurs en ligne. */
  online: Player[];
  schedule: Schedule;
}

/** Ce qui est arrivé aux joueurs : ceux qui arrivent, ou dont on sait plus ; les numéros de ceux qui partent ; ce que l'équipe a décidé. */
interface Happened {
  came: Player[];
  went?: number[];
  decided?: (Past & { who: string })[];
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
  online: [] as Player[],
  /** Combien d'arrivées et de départs, et de décisions de l'équipe, depuis que la page est là : ce qu'elle a cherché avant n'est plus à jour. */
  moves: 0,
  decided: 0,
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
/** Combien sont là : la liste le sait dès l'ouverture de la page, les chiffres deux secondes plus tard. */
export const players = () => (can('online') ? server.online.length : (latest()?.players ?? 0));

/** `all` : tout, à chaque connexion ; le reste, au fil de l'eau. */
export type News = { all: All } | { why: Why } | { numbers: Numbers } | Happened | { trips: [number, number][] } | Partial<Omit<All, 'numbers'>>;

/** Les dernières lignes. Trop nombreuses, les plus vieilles ordinaires sortent d'abord : une erreur comptée se retrouve. */
function last(lines: Line[]): Line[] {
  for (let over = lines.length - LINES_MAX; over > 0; over--) {
    const out = lines.findIndex((l, i) => i > ERRORS_MAX || l.level !== 'error');
    lines.splice(out > ERRORS_MAX ? 0 : out, 1);
  }
  return lines;
}

export function told(n: News): void {
  if ('all' in n) {
    const { whys = [], ...all } = n.all;
    // Tout est là : c'est seulement maintenant que la page a retrouvé le serveur.
    Object.assign(server, all, { whys: Object.fromEntries(whys.map((w) => [w.resource, w])), lost: false, ready: true, moves: server.moves + 1 });
  } else if ('numbers' in n) server.numbers = [...server.numbers, n.numbers].slice(-NUMBERS_MAX);
  else if ('came' in n) {
    const { came, went = [], decided = [] } = n;
    // Les départs d'abord : un numéro rendu puis repris est quelqu'un d'autre.
    if (went.length) server.online = server.online.filter((p) => !went.includes(p.id!));
    const known = new Set(server.online.map((p) => p.id));
    // Un joueur déjà là, dont on sait maintenant plus, garde sa place.
    for (const p of came) if (known.has(p.id)) Object.assign(server.online.find((o) => o.id === p.id)!, p);
    const more = came.filter((p) => !known.has(p.id));
    if (more.length) server.online = [...server.online, ...more];
    server.moves += went.length + more.length;
    server.decided += decided.length;
  } else if ('trips' in n) {
    const trips = new Map(n.trips);
    for (const p of server.online) p.trip = trips.get(p.id!) ?? p.trip;
  } else if ('why' in n) {
    server.whys[n.why.resource] = n.why;
    server.measuring = null;
  } else {
    const { lines, deeds, ...rest } = n;
    // Il s'arrête : tous ceux qui étaient là sont maintenant déjà venus.
    if (rest.online) server.moves += 1;
    if (lines) server.lines = last([...server.lines, ...lines]);
    if (deeds) {
      let wrong = 0;
      server.deeds = [...deeds, ...server.deeds].filter((d) => d.what !== 'wrong_password' || ++wrong <= WRONG_MAX).slice(0, DEEDS_MAX);
    }
    Object.assign(server, rest);
    // Ceux d'avant l'arrêt ne valent rien pour le suivant.
    if (rest.status && !alive()) server.numbers = [];
  }
}

export type Ask =
  | { do: 'command'; line: string }
  | { do: 'restart' | 'stop' | 'start' | 'open_port' }
  | { do: 'why'; resource: string }
  /** `who` : son identifiant, ou « #12 » pour expulser le joueur 12 quand il n'en a pas. */
  | { do: 'warn' | 'kick' | 'ban' | 'unban'; who: string; name: string; reason: string; hours?: number }
  | { do: 'announce'; text: string }
  | { do: 'schedule'; hours: string[] }
  | { do: 'skip'; next?: number };

/** Ce que la page va chercher, pour elle seule : ceux déjà venus et les bannis, d'après un nom ou le début d'un identifiant ; un joueur et son histoire. */
export type Find = { do: 'gone' | 'banned'; words: string } | { do: 'player'; who: string };

/** La façon de parler au serveur : le vrai, ou celui d'exemple. */
export interface Wire {
  /** Faux : il faut d'abord entrer. */
  open(): Promise<boolean>;
  ask(what: Ask): Promise<void>;
  /** Rien : il ne sait pas, ou ne répond pas. */
  find(what: Find): Promise<Found | One | null>;
  /** Le texte d'un relevé de plantage. */
  report(name: string): Promise<string>;
}

/** Dès que quelqu'un regarde cet onglet. */
const seen = () => new Promise<void>((done) => (document.hidden ? document.addEventListener('visibilitychange', () => done(), { once: true }) : done()));

/** Un fil, jusqu'à ce qu'il casse. `gone` : plus aucun programme à cette adresse ; `hidden` : lâché, personne ne regarde. */
async function listen(): Promise<'out' | 'denied' | 'lost' | 'gone' | 'hidden'> {
  const end = new AbortController();
  let [silence, hidden, forgotten] = [0, 0, false];
  const looked = () => {
    clearTimeout(hidden);
    if (document.hidden && !afar) hidden = window.setTimeout(() => ((forgotten = true), end.abort()), HIDDEN);
  };
  const heard = () => {
    clearTimeout(silence);
    silence = window.setTimeout(() => end.abort(), SILENCE);
  };
  let answer: Response | undefined;
  try {
    heard();
    looked();
    document.addEventListener('visibilitychange', looked);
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
    return forgotten ? 'hidden' : answer || end.signal.aborted ? 'lost' : 'gone';
  } finally {
    clearTimeout(silence);
    clearTimeout(hidden);
    document.removeEventListener('visibilitychange', looked);
  }
}

const real: Wire = {
  async open() {
    if (!(await enter())) return false;
    void (async () => {
      for (let wait = 500, gone = 0; ; wait = server.lost ? Math.min(wait * 2, 5_000) : 500) {
        const end = await listen();
        gone = end === 'gone' ? gone + 1 : 0;
        if (end === 'hidden') {
          await seen();
          continue;
        }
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
  async find(what) {
    const answer = await fetch('./api/find', { method: 'POST', headers: { ...pass(), 'Content-Type': 'application/json' }, body: JSON.stringify(what) });
    if (answer.status === 401) server.out = true;
    return answer.ok ? ((await answer.json()) as Found | One) : null;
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
export const list = (what: 'gone' | 'banned', words: string) => wire.find({ do: what, words }).catch(() => null) as Promise<Found | null>;
export const one = (who: string) => wire.find({ do: 'player', who }).catch(() => null) as Promise<One | null>;

/** Ce qui désigne un joueur, dans l'adresse de la page et dans une demande. */
export const whose = (p: Player) => p.who ?? `#${p.id}`;
