// Une commande avant de partir. Celles qui arrêtent ou écartent quelqu'un se confirment, d'où qu'elles viennent.
import { ask } from './link.svelte';

const HARD = /^\s*(quit|exit|stop|restart|ban|kick|wipe)\b/i;

export const pending = $state<{ line: string; server: 'restart' | 'stop' | '' }>({ line: '', server: '' });

export function order(line: string): void {
  const text = line.trim();
  if (!text) return;
  if (HARD.test(text)) pending.line = text;
  else void ask({ do: 'command', line: text });
}

export function confirm(): void {
  if (pending.server) void ask({ do: pending.server });
  else if (pending.line) void ask({ do: 'command', line: pending.line });
  forget();
}

export function forget(): void {
  pending.line = '';
  pending.server = '';
}
