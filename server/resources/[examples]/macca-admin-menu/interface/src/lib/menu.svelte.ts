// Le menu en liste : la page
// est le miroir de la pile tenue par le Lua. Elle ne garde en propre que la ligne visée et la fenêtre de chaque
// niveau ; chaque geste (choisir, changer, revenir, la souris) part au Lua, qui renvoie l'état.

import type { Pad } from './glyphs';
import { nuiCall } from './nui';

export type ItemType = 'button' | 'separator' | 'checkbox' | 'list' | 'slider';

export interface Item {
  index: number;
  type: ItemType;
  label: string;
  description?: string;
  disabled?: boolean;
  /** Texte à droite d'un bouton : un état, une valeur. */
  trailing?: string;
  /** Le bouton ouvre un sous-menu : chevron à droite, le Lua navigue. */
  submenu?: boolean;
  /** Une ligne qu'on peut mettre en favori (F) : son état ; absent, la ligne n'en a pas. */
  favorite?: boolean;
  /** Des mots en plus pour la recherche (le nom technique d'un modèle). */
  keywords?: string;
  /** Une couleur, montrée par une pastille à droite. */
  swatch?: string;
  /** case : booléen. liste : rang à partir de 1. curseur : la valeur. */
  value?: boolean | number;
  options?: { label: string }[];
  min?: number;
  max?: number;
  step?: number;
}

export interface LevelDto {
  id: string;
  title: string;
  subtitle?: string;
  items: Item[];
}

export interface StateDto {
  stack: string[];
  level: LevelDto;
}

interface Level extends LevelDto {
  hovered: number;
  /** Le premier rang montré, parmi les lignes affichées (toutes, ou celles de la recherche). */
  first: number;
}

/** Pour comparer sans tenir compte des majuscules ni des accents. */
function normalize(text: string): string {
  return text.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
}

/** La ligne répond à la recherche : chaque mot tapé se trouve dans son libellé, sa droite ou ses mots-clés. */
function matches(item: Item, query: string): boolean {
  const text = normalize(`${item.label} ${item.trailing ?? ''} ${item.keywords ?? ''}`);
  return query.split(/\s+/).every((word) => text.includes(word));
}

/** Les lignes visibles d'un coup. */
export const WINDOW = 10;

/** Un tableau Lua vide arrive en objet `{}`. */
function asArray<T>(value: unknown): T[] {
  return Array.isArray(value) ? (value as T[]) : [];
}

function hoverable(item: Item | undefined): boolean {
  return item !== undefined && item.type !== 'separator';
}

/** Désactivé : survolable, mais refuse toute action. */
export function isBlocked(item: Item): boolean {
  return item.disabled === true;
}

function firstHover(n: Level): number {
  const firstIndex = n.items.findIndex((i) => hoverable(i) && !isBlocked(i));
  if (firstIndex >= 0) return firstIndex;
  return Math.max(0, n.items.findIndex(hoverable));
}

class MenuState {
  stack = $state<Level[]>([]);
  mouse = $state(false);
  /** La manette, si c'est avec elle qu'on a fait le dernier geste. */
  pad = $state<Pad>(null);
  /** La recherche du niveau visible (Tab) : `null` hors recherche ; le texte tapé sinon. */
  query = $state<string | null>(null);

  level = $derived(this.stack[this.stack.length - 1]);
  searching = $derived(this.query !== null);

  /** Les rangs des lignes affichées : toutes, ou celles qui répondent à la recherche (sans les séparateurs). */
  indices = $derived.by(() => {
    const n = this.level;
    if (!n) return [] as number[];
    const q = normalize((this.query ?? '').trim());
    if (!q) return n.items.map((_, i) => i);
    return n.items.flatMap((item, i) => (item.type !== 'separator' && matches(item, q) ? [i] : []));
  });

  /** Les lignes de la fenêtre : l'item et son rang dans le niveau. */
  rows = $derived.by(() => {
    const n = this.level;
    if (!n) return [] as { item: Item; position: number }[];
    return this.indices.slice(n.first, n.first + WINDOW).map((position) => ({ item: n.items[position], position }));
  });

  hoveredItem = $derived.by(() => {
    const n = this.level;
    if (!n || !this.indices.includes(n.hovered)) return undefined;
    return n.items[n.hovered];
  });
  scrollable = $derived(this.indices.length > WINDOW);

  /** Le « 3 / 12 » de l'en-tête : la ligne visée parmi celles qu'on peut viser (dans la recherche, s'il y en a une). */
  count = $derived.by(() => {
    const n = this.level;
    let position = 0;
    let total = 0;
    if (!n) return { position, total };
    for (const p of this.indices) {
      if (!hoverable(n.items[p])) continue;
      total += 1;
      if (p <= n.hovered) position += 1;
    }
    return { position, total };
  });

  apply(state: StateDto): void {
    const ids = asArray<string>(state.stack);
    const received = state.level;
    if (!received || ids[ids.length - 1] !== received.id) return;

    // Les niveaux communs gardent leur visée ; les nouveaux partent de leur première ligne active.
    let shared = true;
    const nextStack = ids.map((id, i): Level => {
      const previous = shared ? this.stack[i] : undefined;
      if (previous?.id === id) return previous;
      shared = false;
      return { id, title: '', items: [], hovered: -1, first: 0 };
    });
    const current = nextStack[nextStack.length - 1];
    // Un autre niveau que celui qu'on cherchait : la recherche s'arrête.
    if (this.level?.id !== current.id || this.stack.length !== nextStack.length) this.query = null;
    current.title = received.title;
    current.subtitle = received.subtitle;
    current.items = asArray<Item>(received.items).map((item) => ({ ...item, options: asArray(item.options) }));
    if (current.hovered < 0 || !hoverable(current.items[current.hovered])) current.hovered = firstHover(current);
    current.hovered = Math.min(current.hovered, Math.max(0, current.items.length - 1));
    this.stack = nextStack;
    this.#aimInRows();
  }

  #reframe(): void {
    const n = this.level;
    if (!n) return;
    const indices = this.indices;
    const max = Math.max(0, indices.length - WINDOW);
    const k = indices.indexOf(n.hovered);
    if (k >= 0) {
      if (k < n.first) n.first = k;
      else if (k >= n.first + WINDOW) n.first = k - WINDOW + 1;
    }
    n.first = Math.max(0, Math.min(n.first, max));
  }

  /** La visée sur la première ligne active de ce qui est affiché, si elle n'y est plus. */
  #aimInRows(): void {
    const n = this.level;
    if (!n) return;
    const indices = this.indices;
    if (!indices.includes(n.hovered)) {
      const firstActive = indices.find((p) => hoverable(n.items[p]) && !isBlocked(n.items[p]));
      n.hovered = firstActive ?? indices.find((p) => hoverable(n.items[p])) ?? n.hovered;
    }
    this.#reframe();
  }

  /** Tab : la recherche s'ouvre ; Tab encore, ou Échap, la ferme. */
  toggleSearch(): void {
    if (!this.level) return;
    if (this.query === null) {
      this.query = '';
    } else {
      this.closeSearch();
    }
  }

  typeLetter(letter: string): void {
    const n = this.level;
    if (!n || this.query === null) return;
    this.query += letter;
    n.first = 0;
    this.#aimInRows();
  }

  /** Retour arrière dans la recherche : une lettre de moins ; plus rien, la recherche se ferme. */
  deleteLetter(): void {
    if (this.query === null) return;
    if (this.query === '') {
      this.closeSearch();
      return;
    }
    this.query = this.query.slice(0, -1);
    this.#aimInRows();
  }

  closeSearch(): void {
    this.query = null;
    this.#reframe();
  }

  /** F : la ligne visée entre dans les favoris, ou en sort (le Lua garde la liste). */
  toggleFavorite(): void {
    const item = this.hoveredItem;
    if (!item || item.favorite === undefined) return;
    item.favorite = !item.favorite;
    this.#gesture('favorite', item, item.favorite);
  }

  #gesture(action: 'select' | 'change' | 'back' | 'favorite', item?: Item, value?: boolean | number): void {
    const n = this.level;
    if (!n) return;
    void nuiCall('gesture', { action, level: n.id, index: item?.index, value }).catch(() => {});
  }

  /** Les items désactivés restent survolables : leur description dit pourquoi. */
  move(step: number): void {
    const n = this.level;
    const indices = this.indices;
    const total = indices.length;
    if (!n || total === 0) return;
    let k = indices.indexOf(n.hovered);
    if (k < 0) k = step > 0 ? -1 : 0;
    for (let attempt = 0; attempt < total; attempt += 1) {
      k = (k + step + total) % total;
      if (!hoverable(n.items[indices[k]])) continue;
      n.hovered = indices[k];
      this.#reframe();
      return;
    }
  }

  hover(position: number): void {
    const n = this.level;
    if (!n || n.hovered === position || !hoverable(n.items[position])) return;
    n.hovered = position;
    this.#reframe();
  }

  /** Molette : la fenêtre glisse, la visée reste. */
  scroll(step: number): void {
    const n = this.level;
    if (!n) return;
    const max = Math.max(0, this.indices.length - WINDOW);
    n.first = Math.max(0, Math.min(n.first + step, max));
  }

  confirm(): void {
    const item = this.hoveredItem;
    if (!item || item.type === 'separator' || isBlocked(item)) return;
    if (item.type === 'checkbox') {
      this.#toggle(item);
      return;
    }
    const value = item.type === 'list' || item.type === 'slider' ? item.value : undefined;
    this.#gesture('select', item, value);
  }

  /** La liste boucle, le curseur bute à ses bornes. */
  adjust(direction: -1 | 1): void {
    const item = this.hoveredItem;
    if (!item || item.type === 'button' || item.type === 'separator' || isBlocked(item)) return;
    if (item.type === 'checkbox') {
      this.#toggle(item);
    } else if (item.type === 'list') {
      const total = item.options?.length ?? 0;
      if (total === 0) return;
      const currentValue = typeof item.value === 'number' ? item.value : 1;
      item.value = ((currentValue - 1 + direction + total) % total) + 1;
      this.#gesture('change', item, item.value);
    } else {
      const min = item.min ?? 0;
      const max = item.max ?? 100;
      const currentValue = typeof item.value === 'number' ? item.value : min;
      const nextValue = Math.max(min, Math.min(currentValue + direction * (item.step ?? 1), max));
      if (nextValue === currentValue) return;
      item.value = nextValue;
      this.#gesture('change', item, nextValue);
    }
  }

  #toggle(item: Item): void {
    item.value = !item.value;
    this.#gesture('change', item, item.value);
  }

  /** Faux au premier niveau : c'est alors au menu de se fermer. */
  back(): boolean {
    if (this.stack.length <= 1) return false;
    this.#gesture('back');
    return true;
  }

  /** Le dernier geste vient de cette manette, ou du clavier (`null`). Le Lua coupe alors au jeu les boutons du menu. */
  uses(pad: Pad): void {
    if (this.pad === pad) return;
    this.pad = pad;
    void nuiCall('pad', { active: pad !== null }).catch(() => {});
  }

  toggleMouse(): void {
    if (this.stack.length > 0) void nuiCall('mouse').catch(() => {});
  }

  clear(): void {
    this.stack = [];
    this.mouse = false;
    this.query = null;
  }
}

export const menu = new MenuState();
