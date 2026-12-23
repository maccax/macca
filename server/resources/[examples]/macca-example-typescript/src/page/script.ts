// The link between the page and the script of the game.

import type { Ask, ToPage } from '../messages';

declare function GetParentResourceName(): string;

/** Asks the script something (`RegisterNUICallback`), and waits for its answer. */
export async function ask<K extends keyof Ask>(name: K, question: Ask[K][0]): Promise<Ask[K][1]> {
  const answer = await fetch(`https://${GetParentResourceName()}/${name}`, { method: 'POST', body: JSON.stringify(question) });
  if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
  return answer.json();
}

/** Listens to what the script sends (`SendNUIMessage`). */
export function listen(f: (message: ToPage) => void) {
  addEventListener('message', (e: MessageEvent<ToPage>) => f(e.data));
}
