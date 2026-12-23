// La manette, relue à chaque image tant que le menu est ouvert (`navigator.getGamepads`, disposition « standard »). Un bouton tenu se répète :
// la croix seulement.

import type { Pad } from './glyphs';

export type PadButton = 'up' | 'down' | 'left' | 'right' | 'a' | 'b' | 'y';

const BUTTONS: [number, PadButton][] = [
  [12, 'up'], [13, 'down'], [14, 'left'], [15, 'right'], [0, 'a'], [1, 'b'], [3, 'y'],
];
const CROSS = new Set<PadButton>(['up', 'down', 'left', 'right']);
/** RB tenu : la croix ouvre et ferme le menu, elle n'y navigue pas. */
const RB = 5;
const FIRST_REPEAT_MS = 350;
const NEXT_REPEAT_MS = 80;

/** La marque, d'après le nom que la manette se donne. */
function brand(id: string): Exclude<Pad, null> {
  return /playstation|dualsense|dualshock|054c/i.test(id) ? 'playstation' : 'lettres';
}

/** La manette branchée ; `null` : aucune. */
export function connectedPad(): Pad {
  const pad = navigator.getGamepads().find((p) => p !== null);
  return pad ? brand(pad.id) : null;
}

/** Écoute la manette jusqu'à ce que la fonction rendue soit appelée. */
export function watchPad(press: (button: PadButton, pad: Exclude<Pad, null>) => void): () => void {
  /** Par bouton tenu : l'heure de sa prochaine répétition. */
  const held = new Map<PadButton, number>();
  /** Ce qui est tenu au premier regard vient d'ouvrir le menu : sans effet jusqu'à ce qu'on le relâche. */
  let opening = true;
  let frame = 0;
  const read = (now: number) => {
    frame = requestAnimationFrame(read);
    const pad = navigator.getGamepads().find((p) => p !== null);
    // Aucune manette au premier regard : son premier bouton comptera, la page ne la voit qu'à ce moment-là.
    if (!pad) {
      opening = false;
      return;
    }
    for (const [index, button] of BUTTONS) {
      if (!pad.buttons[index]?.pressed) {
        held.delete(button);
        continue;
      }
      const next = held.get(button);
      if (next === undefined && (opening || pad.buttons[RB]?.pressed)) {
        held.set(button, Infinity);
        continue;
      }
      if (next === undefined) held.set(button, now + FIRST_REPEAT_MS);
      else if (CROSS.has(button) && now >= next) held.set(button, now + NEXT_REPEAT_MS);
      else continue;
      press(button, brand(pad.id));
    }
    opening = false;
  };
  frame = requestAnimationFrame(read);
  return () => cancelAnimationFrame(frame);
}
