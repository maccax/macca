// Ce que se disent la page et le script du jeu : écrit une fois, vérifié des deux côtés.

export interface Car {
  model: string;
  name: string;
  /** Combien de fois elle est sortie depuis le démarrage du serveur. */
  taken: number;
}

/** Ce que le script envoie à la page. */
export type ToPage = { action: 'open'; cars: Car[] } | { action: 'cars'; cars: Car[] } | { action: 'close' };

/** Ce que la page demande au script : la question, puis la réponse. */
export interface Ask {
  ready: [question: null, answer: Car[] | null];
  take: [question: { model: string }, answer: null];
  close: [question: null, answer: null];
}
