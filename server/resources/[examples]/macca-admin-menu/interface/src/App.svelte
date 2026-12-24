<script lang="ts">
  import { connectedPad, watchPad, type PadButton } from './lib/gamepad';
  import type { Pad } from './lib/glyphs';
  import { nuiCall, onMessage } from './lib/nui';
  import { menu, type StateDto } from './lib/menu.svelte';
  import { setWords } from './lib/words.svelte';
  import Menu from './Menu.svelte';
  import Sheet, { type Block } from './Sheet.svelte';

  let sheet = $state<Block[]>([]);
  let result = $state('');
  let failed = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  $effect(() =>
    onMessage((m) => {
      if (m.action === 'state') menu.apply(m as unknown as StateDto);
      else if (m.action === 'words') setWords(m.words);
      else if (m.action === 'close') {
        menu.clear();
        result = '';
      } else if (m.action === 'mouse') menu.mouse = m.active === true;
      // Elle vient d'ouvrir le menu, mais la page ne la voit qu'à son prochain bouton.
      else if (m.action === 'pad') menu.pad = connectedPad() ?? 'lettres';
      else if (m.action === 'sheet') sheet = Array.isArray(m.blocks) ? (m.blocks as Block[]) : [];
      else if (m.action === 'result' && typeof m.text === 'string') {
        result = m.text;
        failed = m.failed === true;
        clearTimeout(timer);
        timer = setTimeout(() => (result = ''), 4000);
      }
    }),
  );

  function close() {
    void nuiCall('close').catch(() => {});
  }

  // La recherche ouverte reprend tout le clavier au jeu (0.1.6) : le Lua le dit au moteur. Suivie ici, elle couvre
  // toutes les façons de l'ouvrir ou de la fermer (Tab, Échap, Retour arrière, un autre niveau).
  $effect(() => {
    const active = menu.searching;
    void nuiCall('search', { active }).catch(() => {});
  });

  // La manette : la croix, A, B, Y. B ferme au premier niveau.
  function onPad(button: PadButton, pad: Exclude<Pad, null>) {
    menu.uses(pad);
    if (menu.searching) menu.closeSearch();
    if (button === 'up') menu.move(-1);
    else if (button === 'down') menu.move(1);
    else if (button === 'left') menu.adjust(-1);
    else if (button === 'right') menu.adjust(1);
    else if (button === 'a') menu.confirm();
    else if (button === 'y') menu.toggleFavorite();
    else if (!menu.back()) close();
  }

  const open = $derived(menu.level !== undefined);
  $effect(() => (open ? watchPad(onPad) : undefined));

  // Les touches du menu. Alt bascule la souris au relâchement, s'il a été pressé seul et
  // bref.
  const ALT_MAX_MS = 500;
  let altSince = 0;

  function onKeyDown(event: KeyboardEvent) {
    if (event.code !== 'AltLeft') altSince = 0;
    if (!menu.level) return;
    menu.uses(null);
    // La recherche (Tab) : les lettres s'y ajoutent ; Retour arrière efface ; Échap ou Tab la ferment. Les flèches
    // et Entrée gardent leur rôle dans ce qui est affiché.
    if (menu.searching) {
      if (event.code === 'Escape' || event.code === 'Tab') {
        if (!event.repeat) menu.closeSearch();
        event.preventDefault();
        return;
      }
      if (event.code === 'Backspace') {
        menu.deleteLetter();
        event.preventDefault();
        return;
      }
      if (event.key.length === 1 && !event.ctrlKey && !event.altKey && !event.metaKey) {
        menu.typeLetter(event.key);
        event.preventDefault();
        return;
      }
    }
    switch (event.code) {
      case 'Tab':
        if (!event.repeat) menu.toggleSearch();
        break;
      case 'KeyF':
        if (!event.repeat) menu.toggleFavorite();
        break;
      case 'ArrowDown':
        menu.move(1);
        break;
      case 'ArrowUp':
        menu.move(-1);
        break;
      case 'ArrowLeft':
        menu.adjust(-1);
        break;
      case 'ArrowRight':
        menu.adjust(1);
        break;
      case 'Enter':
      case 'NumpadEnter':
        if (!event.repeat) menu.confirm();
        break;
      case 'Backspace':
        if (!event.repeat && !menu.back()) close();
        break;
      case 'Escape':
      case 'F6':
        if (!event.repeat) close();
        break;
      case 'AltLeft':
        if (!event.repeat) altSince = event.timeStamp;
        break;
      default:
        return;
    }
    event.preventDefault();
  }

  function onKeyUp(event: KeyboardEvent) {
    if (event.code !== 'AltLeft' || !menu.level) return;
    const since = altSince;
    altSince = 0;
    if (since > 0 && event.timeStamp - since < ALT_MAX_MS) menu.toggleMouse();
    event.preventDefault();
  }
</script>

<svelte:window onkeydown={onKeyDown} onkeyup={onKeyUp} />

<Menu {result} {failed} />
<Sheet blocks={sheet} />
