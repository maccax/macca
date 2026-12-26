// Ce que le serveur dit à la page. Les temps sont en microsecondes, les tailles en octets, les heures en millisecondes depuis 1970.

export type State = 'starting' | 'running' | 'stopping' | 'stopped' | 'stuck';

export interface Status {
  name: string;
  version: string;
  state: State;
  since: number;
  /** Ses places ; inconnues tant qu'il n'a pas démarré une fois. */
  slots?: number | null;
  /** Le port des joueurs, et ce que le pare-feu de Windows leur en ferme : `UDP`, le jeu ; `TCP`, les fichiers. */
  port?: number | null;
  shut?: string[] | null;
  /** On a demandé de l'ouvrir : Windows attend un accord (`waiting`), ou pourquoi il est resté fermé. */
  asked?: '' | 'waiting' | 'consent' | 'ruled' | 'other';
  /** Ce qu'est sa version aujourd'hui, si nous en disons quelque chose. */
  mark?: 'latest' | 'recommended' | null;
  /** Celle où aller, s'il y en a une, et ce qu'elle est ; un serveur d'avant la 0.8.2 ne le dit pas : la dernière. */
  newer?: string | null;
  newer_mark?: 'latest' | 'recommended' | null;
  commands: string[];
  /** Ce que ce serveur sait faire en plus : la page ne montre pas le reste. Jamais `players` : la page de la 0.7.2, qui peut regarder un serveur plus récent de loin, montrerait la sienne, qui n'a jamais eu de serveur derrière elle. */
  can?: ('online' | 'history' | 'warn' | 'announce' | 'schedule')[];
}

/** Entré de loin : son nom, et ce que ses droits lui ouvrent. Sur la machine du serveur, tout est ouvert. */
export interface Me {
  name: string;
  /** Arrêter et redémarrer. */
  quit: boolean;
  commands: string[];
}

export interface Numbers {
  at: number;
  players: number;
  max: number;
  waiting: number;
  /** La part du temps que les scripts ont prise : à 1, le serveur est plein. */
  busy: number;
  /** Le battement le plus long de la seconde. */
  longest: number;
  /** Par seconde : ce que les ressources envoient, puis la synchronisation du jeu et la connexion, puis les fichiers. */
  sent: { resources: number; game: number; files: number };
  /** Aller et retour de la moitié des joueurs, en millisecondes ; part des paquets perdus. */
  trip: number;
  lost: number;
  memory: number;
}

export interface Resource {
  name: string;
  state: 'started' | 'stopped' | 'failed';
  /** Son temps à chaque battement, en moyenne, et le plus long. */
  mean: number;
  longest: number;
  memory: number;
  /** Ce qu'elle envoie aux joueurs, par seconde. */
  sent: number;
  /** Ses erreurs des dernières 24 heures. */
  errors: number;
}

export type Kind = 'thread' | 'event' | 'command' | 'export' | 'state' | 'arrival' | 'other';

/** Ce qu'une mesure de quelques secondes a trouvé dans une ressource. */
export interface Why {
  resource: string;
  at: number;
  seconds: number;
  /** Ce qui prend son temps : où, quoi, combien de fois par seconde, combien à chaque fois, quelle part du total. */
  time: { where: string; kind: Kind; rate: number; each: number; share: number }[];
  /** Ce qu'elle envoie : quoi, combien de fois par seconde, à combien de joueurs, combien par seconde. */
  sends: { name: string; kind: Kind; rate: number; players: number; bytes: number }[];
}

export interface Line {
  id: number;
  at: number;
  level: 'info' | 'alert' | 'error' | 'typed';
  /** La ressource, ou rien pour le serveur ; celui qui a tapé, pour une commande. */
  from: string;
  text: string;
}

export interface Deed {
  at: number;
  /** Le nom qu'il se donne, et son identifiant, prouvé ; rien : la machine du serveur. */
  who: string;
  id?: string;
  /** `settings` : ses réglages ont une erreur, il n'a pas démarré ; `gave_up` : trop de plantages, il n'est plus relancé. */
  what: 'entry' | 'command' | 'restart' | 'stop' | 'start' | 'warn' | 'kick' | 'ban' | 'unban' | 'crash' | 'stuck' | 'settings' | 'gave_up' | 'port' | 'wrong_password' | 'schedule' | 'skip' | 'planned' | 'frozen';
  detail: string;
  /** Un relevé à lire. */
  report?: string;
}

/** Un joueur en ligne, déjà venu, ou banni. */
export interface Player {
  /** Son numéro en jeu ; rien quand il est parti. */
  id?: number;
  name: string;
  /** Son identifiant, le même à chaque visite : `macca:…`. Rien s'il n'en a pas prouvé un ; une adresse, pour un bannissement posé dans la console. */
  who?: string;
  /** Arrivé à, ou vu pour la dernière fois à ; rien pour un banni qui n'est jamais venu. */
  since?: number;
  trip?: number;
  /** Ce que le carnet sait de lui : sa première visite, et tout son temps de jeu avant celle-ci, en millisecondes. */
  first?: number;
  played?: number;
  banned?: Ban;
}

/** Sans `until`, pour toujours. */
export interface Ban {
  at: number;
  until?: number;
  reason: string;
  by: string;
}

/** Ce qui est arrivé à un joueur. */
export interface Past extends Ban {
  what: 'warned' | 'kicked' | 'banned' | 'unbanned';
}

/** Ce que rend une recherche : les plus récents, et combien il y en a en tout. */
export interface Found {
  count: number;
  list: Player[];
}

/** Un seul joueur, et son histoire. */
export interface One {
  player?: Player;
  banned?: Ban;
  past: Past[];
}

/** Les redémarrages prévus : les heures du jour, « 06:00 », et le prochain. */
export interface Schedule {
  hours: string[];
  next?: number;
  /** Ces heures sont celles de la machine du serveur : son décalage avec l'heure universelle, en minutes. */
  offset?: number;
}

export interface Day {
  /** Un point toutes les dix minutes, de la plus ancienne à maintenant ; rien quand le serveur était arrêté. */
  today: (number | null)[];
  before: (number | null)[];
}
