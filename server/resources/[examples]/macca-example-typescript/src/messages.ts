// What the page and the script of the game tell each other: written once, checked on both sides.

export interface Car {
  model: string;
  name: string;
  /** How many times it was taken since the server started. */
  taken: number;
}

/** What the script sends to the page. */
export type ToPage = { action: 'open'; cars: Car[] } | { action: 'cars'; cars: Car[] } | { action: 'close' };

/** What the page asks the script: the question, then the answer. */
export interface Ask {
  ready: [question: null, answer: Car[] | null];
  take: [question: { model: string }, answer: null];
  close: [question: null, answer: null];
}
