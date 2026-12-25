// Entrer. La clé à usage unique arrive dans l'adresse, après le `#` : rien de ce qui le suit ne part dans une requête ni dans un journal. La page l'échange contre un jeton, et l'efface aussitôt.
// Le jeton voyage dans un en-tête, jamais dans un cookie : un cookie de 127.0.0.1 partirait vers tous les programmes de la machine.

const TOKEN = 'macca-console';
const KEY = /^#key-([\w-]+)$/;
let token = '';

function kept(value?: string): string {
  try {
    if (value !== undefined) localStorage.setItem(TOKEN, value);
    return localStorage.getItem(TOKEN) ?? '';
  } catch {
    // Un navigateur qui ne garde rien : le jeton vit le temps de la page.
    return value ?? '';
  }
}

// Un lien collé dans la page déjà ouverte ne la recharge pas : elle repart d'elle-même, et entre avec lui.
addEventListener('hashchange', () => KEY.test(location.hash) && location.reload());

export const pass = (): Record<string, string> => ({ Authorization: `Bearer ${token}` });

export function forget(): void {
  token = kept('');
}

/** Vrai s'il a de quoi entrer. */
export async function enter(): Promise<boolean> {
  const key = KEY.exec(location.hash)?.[1];
  if (key) {
    history.replaceState(null, '', location.pathname);
    try {
      const answer = await fetch('./api/enter', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ key }) });
      if (answer.ok) token = kept(((await answer.json()) as { token: string }).token);
    } catch {
      // Coupé en route : la page dit comment entrer de nouveau.
    }
  }
  token ||= kept();
  return token !== '';
}
