// Le lien de la page avec le script du jeu.

import type { Ask, ToPage } from '../messages';

declare function GetParentResourceName(): string;

/** Demande quelque chose au script (`RegisterNUICallback`), et attend sa réponse. */
export async function ask<K extends keyof Ask>(name: K, question: Ask[K][0]): Promise<Ask[K][1]> {
  const answer = await fetch(`https://${GetParentResourceName()}/${name}`, { method: 'POST', body: JSON.stringify(question) });
  if (!answer.ok) throw new Error(`${name} : ${answer.status}`);
  return answer.json();
}

/** Écoute ce que le script envoie (`SendNUIMessage`). */
export function listen(f: (message: ToPage) => void) {
  addEventListener('message', (e: MessageEvent<ToPage>) => f(e.data));
}
