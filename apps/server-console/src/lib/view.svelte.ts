// Où l'on est dans la page : dans l'adresse, pour que « précédent » marche et qu'un lien mène au même endroit. `#resources-garage`.

export const PAGES = ['home', 'console', 'players', 'resources', 'journal'] as const;
export type Page = (typeof PAGES)[number];

function read(): { page: Page; item: string } {
  const [page, ...item] = location.hash.slice(1).split('-');
  return { page: PAGES.find((p) => p === page) ?? 'home', item: decodeURIComponent(item.join('-')) };
}

export const view = $state(read());
addEventListener('hashchange', () => Object.assign(view, read()));

export const link = (page: Page, item = '') => `#${page}${item && `-${encodeURIComponent(item)}`}`;

export function go(page: Page, item = ''): void {
  location.hash = link(page, item);
}

/** L'heure de la page, une fois par seconde : ce qui dit « depuis ». */
export const time = $state({ now: Date.now() });
setInterval(() => (time.now = Date.now()), 1000);

/** Clair, sombre, ou celui de Windows. */
const THEME = 'macca-theme';
/** Un navigateur peut refuser de garder quoi que ce soit : la page suit alors Windows, sans se plaindre. */
function kept(value?: string): string | null {
  try {
    if (value) localStorage.setItem(THEME, value);
    return localStorage.getItem(THEME);
  } catch {
    return null;
  }
}
const dark = matchMedia('(prefers-color-scheme: dark)');
export const theme = $state({ dark: (kept() ?? (dark.matches ? 'dark' : 'light')) === 'dark' });
const paint = () => (document.documentElement.dataset.theme = theme.dark ? 'dark' : 'light');
paint();
dark.addEventListener('change', (e) => {
  if (!kept()) {
    theme.dark = e.matches;
    paint();
  }
});
export function turn(): void {
  theme.dark = !theme.dark;
  kept(theme.dark ? 'dark' : 'light');
  paint();
}
