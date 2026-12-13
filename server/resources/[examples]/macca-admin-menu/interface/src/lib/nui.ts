// Les échanges avec le Lua de la ressource : un rappel (RegisterNUICallback) et les messages (SendNUIMessage).

declare global {
  interface Window {
    GetParentResourceName?: () => string;
  }
}

export const resource: string = window.GetParentResourceName?.() ?? 'macca-admin-menu';

/** Un rappel du Lua : sa réponse en JSON, ou en texte. */
export async function nuiCall<T = unknown>(name: string, data: unknown = {}): Promise<T> {
  const response = await fetch(`https://${resource}/${name}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(data),
  });
  const text = await response.text();
  try {
    return JSON.parse(text) as T;
  } catch {
    return text as unknown as T;
  }
}

/** Les messages du Lua ; rend de quoi ne plus les écouter. */
export function onMessage(f: (message: Record<string, unknown>) => void): () => void {
  const listener = (e: MessageEvent) => f((e.data ?? {}) as Record<string, unknown>);
  window.addEventListener('message', listener);
  return () => window.removeEventListener('message', listener);
}
