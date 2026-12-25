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
  /** Une version plus récente existe. */
  newer?: string;
  commands: string[];
  /** Ce que ce serveur sait faire en plus : la page ne montre pas le reste. */
  can?: ('players' | 'announce' | 'schedule')[];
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
  what: 'entry' | 'command' | 'restart' | 'stop' | 'start' | 'crash' | 'stuck' | 'settings' | 'gave_up' | 'port' | 'wrong_password';
  detail: string;
  /** Un relevé à lire. */
  report?: string;
}

/** Un joueur en ligne, déjà venu, ou banni. */
export interface Player {
  /** Son numéro en jeu ; rien quand il est parti. */
  id?: number;
  name: string;
  /** Son identifiant Macca : le même à chaque visite. */
  macca: string;
  /** Arrivé à, ou vu pour la dernière fois à. */
  since: number;
  trip?: number;
  /** Son temps de jeu en tout, en minutes. */
  played: number;
  first: number;
  banned?: { until?: number; reason: string; by: string };
}

/** Ce qui est arrivé à un joueur. */
export interface Past {
  at: number;
  what: 'warned' | 'kicked' | 'banned' | 'unbanned' | 'first';
  by: string;
  reason: string;
}

/** Les redémarrages prévus : les heures du jour, « 06:00 », et le prochain. */
export interface Schedule {
  hours: string[];
  next?: number;
}

export interface Day {
  /** Un point toutes les dix minutes, de la plus ancienne à maintenant ; rien quand le serveur était arrêté. */
  today: (number | null)[];
  before: (number | null)[];
}
