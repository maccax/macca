// Ce qu'un libellé de touche (« Échap », « Entrée », « ← → », « Molette ») doit dessiner : les glyphes du pack Kenney
// (`assets/touches/`, voir son LISEZMOI), inlinés au build (`?raw`), à la couleur du texte. Un libellé sans glyphe connu
// retombe sur un cabochon de texte.

/** `name` : la famille et le dessin (`clavier/e`), pour qu'un écran adapte ce qu'il pose dessous. */
export type Glyph = { svg: string; suffix?: string; name: string } | { text: string };

type Family = 'clavier' | 'souris' | 'lettres' | 'playstation';

/** La manette du joueur, quand c'est avec elle qu'il se sert du menu. */
export type Pad = 'lettres' | 'playstation' | null;

const FILES = import.meta.glob('/src/assets/touches/sur-sombre/*/*.svg', {
  eager: true,
  query: '?raw',
  import: 'default',
}) as Record<string, string>;

/** [famille/nom] = le SVG, tel qu'il est sur le disque. */
const SVG: Record<string, string> = {};
for (const [path, content] of Object.entries(FILES)) {
  const m = path.match(/sur-sombre\/([^/]+)\/([^/]+)\.svg$/);
  if (m) SVG[`${m[1]}/${m[2]}`] = content;
}

/** Les touches qui ne s'écrivent pas comme elles se nomment (alias anglais et français). */
const KEYBOARD: Record<string, string> = {
  'échap': 'echap', 'echap': 'echap', 'esc': 'echap', 'escape': 'echap',
  'entrée': 'entree', 'entree': 'entree', 'enter': 'entree',
  'tab': 'tab', 'tabulation': 'tab',
  'maj': 'maj', 'shift': 'maj', 'lshift': 'maj', 'rshift': 'maj',
  'ctrl': 'ctrl', 'control': 'ctrl', 'lcontrol': 'ctrl', 'rcontrol': 'ctrl',
  'alt': 'alt', 'lmenu': 'alt', 'rmenu': 'alt', 'altgr': 'alt',
  'espace': 'espace', 'space': 'espace', 'spacebar': 'espace',
  'retour arrière': 'retour', 'retour arriere': 'retour', 'backspace': 'retour', 'back': 'retour',
  'suppr': 'suppr', 'delete': 'suppr', 'del': 'suppr',
  'verr maj': 'verr_maj', 'capslock': 'verr_maj',
  // Une flèche, une touche ; une paire (« ← → ») se coupe en deux touches.
  '←': 'touche_gauche', '→': 'touche_droite', '↑': 'touche_haut', '↓': 'touche_bas',
  'gauche': 'touche_gauche', 'droite': 'touche_droite', 'haut': 'touche_haut', 'bas': 'touche_bas',
  'up': 'touche_haut', 'down': 'touche_bas', 'left': 'touche_gauche', 'right': 'touche_droite',
  'flèches': 'fleche_fleches',
  'début': 'debut', 'debut': 'debut', 'home': 'debut',
  'inser': 'inser', 'insert': 'inser',
  'windows': 'windows', 'win': 'windows',
  '-': 'moins', '=': 'egal', ',': 'virgule', '.': 'point', ';': 'point_virgule',
  '/': 'barre', '[': 'crochet_ouvre', ']': 'crochet_ferme', '~': 'tilde',
  '+': 'plus', '\\': 'barre_inverse',
  '²': 'carre', '`': 'grave', '^': 'circonflexe',
  'pavé -': 'pave_moins', 'pavé +': 'pave_plus', 'pavé /': 'pave_barre', 'pavé .': 'pave_point',
  'pavé entrée': 'pave_entree', 'num -': 'pave_moins', 'num +': 'pave_plus',
  'cadenas': 'cadenas',
};
for (let i = 0; i <= 9; i++) KEYBOARD[`pavé ${i}`] = `pave_${i}`;

/** La souris ne dépend pas du périphérique courant : c'est toujours la souris. */
const MOUSE: Record<string, string> = {
  'clic': 'gauche', 'clic gauche': 'gauche', 'clic droit': 'droite',
  'double clic': 'gauche', 'molette': 'molette', 'wheel': 'molette',
  'molette haut': 'molette_haut', 'molette bas': 'molette_bas',
  'souris': 'souris', 'glisser': 'souris', 'clic milieu': 'milieu',
};

/** La manette, sous les noms A, B, X, Y ; le dossier `playstation/` porte les mêmes. */
const PAD: Record<string, string> = {
  a: 'a', b: 'b', x: 'x', y: 'y', menu: 'menu', vue: 'vue',
  '▲': 'croix_haut', '▼': 'croix_bas', '◀': 'croix_gauche', '▶': 'croix_droite',
  '◀ ▶': 'croix_horizontal', '▲ ▼': 'croix_vertical', croix: 'croix',
};

/** Deux mots, mais une seule touche : à ne pas découper en deux cabochons. */
const WHOLE = new Set([
  'retour arrière', 'retour arriere', 'verr maj', 'clic gauche', 'clic droit',
  'clic milieu', 'double clic', 'molette haut', 'molette bas',
]);

/** On ne coupe un libellé en plusieurs touches que si chaque morceau est court (« ← → », « Q E »). */
const SHORT = 3;

function find(family: Family, name: string, suffix?: string): Glyph | null {
  const key = `${family}/${name}`;
  const svg = SVG[key];
  if (!svg) return null;
  return suffix ? { svg, suffix, name: key } : { svg, name: key };
}

function oneGlyph(piece: string, pad: Pad): Glyph | null {
  const key = piece.toLowerCase();
  if (pad && PAD[key]) return find(pad, PAD[key]);
  const mouse = MOUSE[key];
  if (mouse) return find('souris', mouse, key === 'double clic' ? '2' : undefined);
  const named = KEYBOARD[key];
  if (named) return find('clavier', named);
  if (/^[a-z0-9]$/.test(key) || /^f([1-9]|1[0-2])$/.test(key)) return find('clavier', key);
  return null;
}

/** Les glyphes d'un libellé. */
export function glyphs(label: string, pad: Pad = null): Glyph[] {
  const text = label.trim();
  if (text === '') return [{ text: '?' }];

  // Une combinaison (« Maj + Z ») : chaque membre se dessine seul, cabochons côte à côte, sans le signe.
  const parts = text.split(/\s\+\s/);
  if (parts.length > 1) return parts.flatMap((m) => glyphs(m, pad));

  const single = oneGlyph(text, pad);
  if (single) return [single];
  if (WHOLE.has(text.toLowerCase())) return [{ text }];

  const pieces = text.split(/\s+/);
  if (pieces.length > 1 && pieces.every((m) => m.length <= SHORT)) {
    return pieces.map((m) => oneGlyph(m, pad) ?? { text: m });
  }
  return [{ text }];
}
