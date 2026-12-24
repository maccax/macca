// The words of the page. English is written here; another language comes from the menu (locales/*.lua), once, with the first menu opened.
const other = $state<{ words: Record<string, string> }>({ words: {} });

export function setWords(words: unknown) {
  if (words && typeof words === 'object') other.words = words as Record<string, string>;
}

export function t(text: string): string {
  return other.words[text] ?? text;
}
