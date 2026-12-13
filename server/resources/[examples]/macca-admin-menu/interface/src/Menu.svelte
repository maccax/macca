<script lang="ts">
  // Le menu en liste : l'en-tête et son
  // compteur, dix lignes, la visée en voile blanc, les cases, les listes et les curseurs à dix crans, le détail de la
  // ligne visée dessous, les commandes en bas à droite.
  import Controls from './lib/components/Controls.svelte';
  import { isBlocked, menu, type Item } from './lib/menu.svelte';

  let { result, failed }: { result: string; failed: boolean } = $props();

  /** Les dix crans d'un curseur. */
  const TEN = Array.from({ length: 10 }, (_, k) => k);

  function displayValue(item: Item): string {
    if (item.type === 'list') return item.options?.[((item.value as number) ?? 1) - 1]?.label ?? '';
    return String(item.value ?? item.min ?? 0);
  }

  function fill(item: Item): number {
    const min = item.min ?? 0;
    const max = item.max ?? 100;
    const value = (item.value as number) ?? min;
    return max > min ? ((value - min) / (max - min)) * 100 : 0;
  }

  function filled(percent: number): number {
    return Math.max(0, Math.min(10, Math.round(percent / 10)));
  }

  function onItemClick(event: MouseEvent, position: number) {
    menu.hover(position);
    const arrow = (event.target as Element).closest<HTMLElement>('[data-direction]');
    if (arrow) menu.adjust(arrow.dataset.direction === '-1' ? -1 : 1);
    else menu.confirm();
  }

  function onWheel(event: WheelEvent) {
    menu.scroll(event.deltaY > 0 ? 1 : -1);
  }

  /** Le niveau d'où l'on vient : le fil au-dessus du titre d'un sous-menu. */
  const parent = $derived(menu.stack.length > 1 ? (menu.stack[menu.stack.length - 2]?.title ?? '') : '');

  const controls = $derived.by(() => {
    const targeted = menu.hoveredItem;
    const variable = targeted && !isBlocked(targeted) && (targeted.type === 'list' || targeted.type === 'slider');
    const checkboxTargeted = targeted && !isBlocked(targeted) && targeted.type === 'checkbox';
    const deep = menu.stack.length > 1;
    // La recherche : proposée dès que la liste dépasse une fenêtre ; pendant la recherche, Retour arrière efface.
    const long = (menu.level?.items.length ?? 0) > 10;
    return [
      { key: 'Entrée', action: checkboxTargeted ? (targeted.value ? 'Décocher' : 'Cocher') : 'Valider' },
      ...(variable ? [{ key: '← →', action: 'Changer' }] : []),
      ...(targeted && targeted.favorite !== undefined ? [{ key: 'F', action: targeted.favorite ? 'Retirer des favoris' : 'Favori' }] : []),
      ...(menu.searching
        ? [{ key: 'Retour arrière', action: 'Effacer' }]
        : [
            ...(long ? [{ key: 'Tab', action: 'Rechercher' }] : []),
            ...(deep ? [{ key: 'Retour arrière', action: 'Retour' }] : []),
          ]),
      { key: 'Alt', action: menu.mouse ? 'Clavier' : 'Souris' },
      ...(menu.mouse && menu.scrollable ? [{ key: 'Molette', action: 'Faire défiler' }] : []),
    ];
  });
</script>

{#if menu.level}
  <div class="cadre" class:souris={menu.mouse}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="panneau arrive" onwheel={onWheel}>
      <header class="entete verre">
        <div class="entete-texte">
          {#if parent}<p class="fil">{parent} &rsaquo;</p>{/if}
          <h1 class="titre">{menu.level.title}</h1>
          {#if menu.searching}
            <p class="soustitre recherche">Recherche : <span class="tape">{menu.query}</span><span class="caret"></span></p>
          {:else if menu.level.subtitle}
            <p class="soustitre">{menu.level.subtitle}</p>
          {/if}
        </div>
        {#if menu.count.total > 1}
          <span class="compteur chiffres">{menu.count.position} / {menu.count.total}</span>
        {/if}
      </header>

      <ul class="liste verre" role="menu">
        {#if menu.searching && menu.indices.length === 0}
          <li class="aucun" role="none">Aucun résultat pour « {menu.query} »</li>
        {/if}
        {#each menu.rows as { item, position } (position)}
          {#if item.type === 'separator'}
            <li class="separateur" class:vide={!item.label} role="separator">{item.label}</li>
          {:else}
            {@const targeted = menu.level.hovered === position}
            <li role="none">
              <button
                class="item"
                class:vise={targeted}
                class:desactive={item.disabled}
                class:verrouille={typeof item.locked === 'string'}
                role={item.type === 'checkbox' ? 'menuitemcheckbox' : 'menuitem'}
                tabindex="-1"
                aria-checked={item.type === 'checkbox' ? item.value === true : undefined}
                aria-disabled={item.disabled}
                aria-current={targeted}
                onmouseenter={() => menu.hover(position)}
                onclick={(event) => onItemClick(event, position)}
              >
                {#if item.favorite}
                  <svg class="etoile" viewBox="0 0 16 16" aria-label="Favori">
                    <path d="M8 1.6l1.9 4 4.3.5-3.2 3 .9 4.3L8 11.2l-3.9 2.2.9-4.3-3.2-3 4.3-.5z" />
                  </svg>
                {/if}
                <span class="label">{item.label}</span>

                {#if typeof item.locked === 'string'}
                  <span class="verrou">
                    <svg class="cadenas" viewBox="0 0 16 16" aria-hidden="true">
                      <rect x="3.5" y="7" width="9" height="6.5" rx="1.2" />
                      <path d="M5.5 7V5.2a2.5 2.5 0 0 1 5 0V7" />
                    </svg>
                    {#if item.locked}<span class="pastille">{item.locked}</span>{/if}
                  </span>
                {:else if item.type === 'button'}
                  {#if item.trailing}<span class="droite chiffres">{item.trailing}</span>{/if}
                  {#if item.submenu}
                    {#if targeted}<span class="ouvrir">Ouvrir</span>{/if}
                    <span class="chevron" aria-hidden="true">
                      <svg viewBox="0 0 10 10"><path d="M3.6 2.2 6.4 5 3.6 7.8" /></svg>
                    </span>
                  {/if}
                {:else if item.type === 'checkbox'}
                  <span class="case" class:cochee={item.value === true} aria-hidden="true">
                    <svg viewBox="0 0 16 16"><path d="M3.5 8.5l3 3 6-7" /></svg>
                  </span>
                {:else}
                  <span class="valeur chiffres">
                    <span class="fleche" data-direction="-1" aria-hidden="true">
                      <svg viewBox="0 0 10 10"><path d="M6.4 2.2 3.6 5l2.8 2.8" /></svg>
                    </span>
                    <span>{displayValue(item)}</span>
                    <span class="fleche" data-direction="1" aria-hidden="true">
                      <svg viewBox="0 0 10 10"><path d="M3.6 2.2 6.4 5 3.6 7.8" /></svg>
                    </span>
                  </span>
                {/if}
              </button>

              {#if item.type === 'slider'}
                {@const lit = filled(fill(item))}
                <div class="crans" class:vise={targeted} class:eteint={isBlocked(item)} aria-hidden="true">
                  {#each TEN as k (k)}<span class:on={k < lit}></span>{/each}
                </div>
              {/if}
            </li>
          {/if}
        {/each}
      </ul>
    </div>

    {#if menu.hoveredItem?.description || result}
      <div class="detail verre arrive">
        <p class="detail-titre">{menu.hoveredItem?.label ?? ''}</p>
        {#if menu.hoveredItem?.description}<p class="description">{menu.hoveredItem.description}</p>{/if}
        {#if result}<p class="resultat" class:echec={failed}>{result}</p>{/if}
      </div>
    {/if}
  </div>

  <!-- Échap (fermer) est ajouté par la barre elle-même, en dernier. -->
  <Controls {controls} closeLabel={menu.searching ? 'Fin de la recherche' : 'Fermer'} />
{/if}

<style>
  .cadre {
    position: fixed;
    top: calc(var(--haut-gauche) + var(--marge-sure) * 100vh);
    left: calc(3.2 * var(--u) + var(--marge-sure) * 100vw);
    display: flex;
    flex-direction: column;
    gap: calc(0.8 * var(--u));
    width: calc(55 * var(--u));
    /* Hors mode souris, la page reçoit quand même les clics : on les ignore. */
    pointer-events: none;
  }

  .cadre.souris {
    pointer-events: auto;
  }

  .panneau {
    display: flex;
    flex-direction: column;
    gap: calc(0.8 * var(--u));
  }

  /* ── L'en-tête ─────────────────────────────────────────────────── */

  .entete {
    position: relative;
    display: flex;
    align-items: center;
    gap: calc(1 * var(--u));
    padding: calc(1.3 * var(--u)) calc(1.4 * var(--u)) calc(1.2 * var(--u)) calc(1.6 * var(--u));
    /* Le fond des écrans, un ton plus clair à gauche : l'en-tête se lit comme une plaque. */
    background: linear-gradient(90deg, rgba(255, 255, 255, 0.045), rgba(255, 255, 255, 0)), var(--fond);
  }

  /* Le bord marqueur des écrans : un liseré teinté en haut à gauche. */
  .entete::before {
    content: '';
    position: absolute;
    left: calc(1.6 * var(--u));
    top: 0;
    width: calc(4 * var(--u));
    height: 3px;
    border-radius: 0 0 2px 2px;
    background: var(--teinte);
  }

  .entete-texte {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .fil {
    margin: 0 0 calc(0.2 * var(--u));
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--machine);
    font-size: calc(1 * var(--t));
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--blanc-40);
  }

  .titre {
    margin: 0;
    overflow-wrap: anywhere;
    font-family: var(--enseigne2);
    font-style: italic;
    font-weight: 800;
    font-size: calc(2.3 * var(--t));
    line-height: 1.05;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--texte);
  }

  .soustitre {
    margin: calc(0.3 * var(--u)) 0 0;
    font-family: var(--machine);
    font-size: calc(1.05 * var(--t));
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--blanc-62);
  }

  .compteur {
    flex: 0 0 auto;
    font-family: var(--machine);
    font-size: calc(1.15 * var(--t));
    white-space: nowrap;
    color: var(--blanc-62);
  }

  /* ── Les lignes ─────────────────────────────────────────────────── */

  .liste,
  .detail {
    background: var(--fond);
  }

  .liste {
    margin: 0;
    list-style: none;
    padding: calc(0.5 * var(--u));
  }

  .separateur,
  .detail-titre {
    padding: calc(0.4 * var(--u)) calc(1.2 * var(--u));
    border-radius: 4px;
    background: linear-gradient(90deg, rgba(255, 255, 255, 0.055), rgba(255, 255, 255, 0));
    font-family: var(--enseigne2);
    font-style: italic;
    font-weight: 800;
    font-size: calc(1.1 * var(--t));
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--blanc-62);
  }

  .separateur {
    margin: calc(1.3 * var(--u)) 0 calc(0.3 * var(--u));
  }

  .separateur:first-child {
    margin-top: 0;
  }

  .separateur.vide {
    height: calc(1.3 * var(--u));
    margin: 0;
    padding: 0;
    background: none;
  }

  .item {
    position: relative;
    z-index: 0;
    display: flex;
    align-items: center;
    gap: calc(1 * var(--u));
    width: 100%;
    min-height: calc(4.2 * var(--u));
    padding: calc(0.55 * var(--u)) calc(1 * var(--u)) calc(0.55 * var(--u)) calc(1.2 * var(--u));
    border: 0;
    border-radius: var(--r-controle);
    background: none;
    text-align: left;
    color: var(--blanc-78);
    font-size: calc(1.55 * var(--t));
    line-height: 1.35;
    cursor: pointer;
    transition: background var(--duree) var(--ease), color var(--duree) var(--ease);
  }

  /* La visée : le voile blanc qui vient de la gauche. Jamais l'or : il est réservé à ce qui est actif. */
  .item.vise {
    background: linear-gradient(90deg, rgba(255, 255, 255, 0.14), rgba(255, 255, 255, 0.02));
    color: var(--texte);
  }

  .item.desactive {
    opacity: 0.35;
  }

  .item.verrouille .label {
    color: var(--blanc-40);
  }

  .item.verrouille.vise .label {
    color: var(--blanc-62);
  }

  .label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* Un favori (F) : une petite étoile d'or devant le libellé. */
  .etoile {
    flex-shrink: 0;
    width: calc(1.5 * var(--u));
    height: calc(1.5 * var(--u));
    fill: var(--or);
  }

  /* La recherche (Tab) : le texte tapé et son curseur clignotant, à la place du sous-titre. */
  .soustitre.recherche {
    color: var(--texte);
  }

  .tape {
    color: var(--or);
  }

  .caret {
    display: inline-block;
    width: 1px;
    height: 1em;
    margin-left: 2px;
    vertical-align: -0.15em;
    background: var(--or);
    animation: clignote 1s steps(1) infinite;
  }

  @keyframes clignote {
    50% {
      opacity: 0;
    }
  }

  .aucun {
    padding: calc(1.1 * var(--u)) calc(1.4 * var(--u));
    font-size: calc(1.2 * var(--t));
    color: var(--blanc-62);
  }

  .verrou {
    display: inline-flex;
    align-items: center;
    gap: calc(0.5 * var(--u));
    flex-shrink: 0;
    color: var(--blanc-40);
  }

  .cadenas {
    display: block;
    width: calc(1.3 * var(--u));
    height: calc(1.3 * var(--u));
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
  }

  .pastille {
    padding: calc(0.15 * var(--u)) calc(0.6 * var(--u));
    border-radius: 3px;
    background: var(--blanc-10);
    color: var(--blanc-78);
    font-family: var(--enseigne2);
    font-style: italic;
    font-weight: 800;
    font-size: calc(1 * var(--t));
    line-height: 1.4;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  .droite {
    flex: 0 1 auto;
    min-width: 0;
    max-width: 60%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: calc(0.1 * var(--u)) calc(0.7 * var(--u));
    border-radius: 4px;
    background: var(--blanc-06);
    font-family: var(--monnaie);
    font-weight: 600;
    font-size: calc(1.45 * var(--t));
    letter-spacing: 0.01em;
    color: var(--blanc-78);
    transition: background var(--duree) var(--ease), color var(--duree) var(--ease);
  }

  .item.vise .droite {
    background: var(--blanc-10);
    color: var(--texte);
  }

  .ouvrir {
    flex: 0 0 auto;
    font-family: var(--machine);
    font-size: calc(1.05 * var(--t));
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--blanc-62);
  }

  .chevron,
  .fleche {
    display: inline-grid;
    place-items: center;
    flex: 0 0 auto;
    color: var(--blanc-40);
  }

  .chevron svg,
  .fleche svg {
    display: block;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .chevron {
    width: calc(1.6 * var(--u));
    height: calc(1.6 * var(--u));
  }

  .chevron svg {
    width: 100%;
    height: 100%;
    stroke-width: 1.5;
  }

  .item.vise .chevron {
    color: var(--texte);
  }

  .valeur {
    display: inline-flex;
    align-items: center;
    gap: calc(0.5 * var(--u));
    flex-shrink: 0;
    color: var(--blanc-62);
  }

  .item.vise .valeur {
    color: var(--texte);
  }

  .fleche {
    width: calc(1.9 * var(--u));
    height: calc(1.9 * var(--u));
    border-radius: 4px;
    background: var(--blanc-06);
    transition: background var(--duree) var(--ease), color var(--duree) var(--ease);
  }

  .fleche svg {
    width: 62%;
    height: 62%;
    stroke-width: 1.7;
  }

  .item.vise .fleche {
    background: var(--blanc-16);
    color: var(--texte);
  }

  .cadre.souris .fleche:hover {
    background: var(--blanc-22);
    color: var(--texte);
  }

  .case {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: calc(1.9 * var(--u));
    height: calc(1.9 * var(--u));
    border-radius: 4px;
    background: rgba(10, 12, 16, 0.55);
    box-shadow: inset 0 0 0 1px var(--blanc-40);
    transition: background var(--duree) var(--ease), box-shadow var(--duree) var(--ease);
  }

  .item.vise .case {
    box-shadow: inset 0 0 0 1px var(--blanc-78);
  }

  .case.cochee,
  .item.vise .case.cochee {
    background: var(--teinte);
    box-shadow: inset 0 0 0 1px var(--teinte);
  }

  .case svg {
    width: 76%;
    height: 76%;
    fill: none;
    stroke: var(--sur-teinte);
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
    opacity: 0;
    transform: scale(0.6);
    transition: opacity var(--duree) var(--ease), transform var(--duree) var(--ease);
  }

  .case.cochee svg {
    opacity: 1;
    transform: none;
  }

  /* Le curseur en dix crans, toujours visibles : le réglage se lit sans viser la ligne. */
  .crans {
    display: grid;
    grid-template-columns: repeat(10, 1fr);
    gap: 3px;
    margin: calc(-0.2 * var(--u)) calc(1 * var(--u)) calc(0.6 * var(--u)) calc(1.2 * var(--u));
  }

  .crans.eteint {
    opacity: 0.35;
  }

  .crans span {
    height: 4px;
    border-radius: 2px;
    background: var(--blanc-10);
    transition: background var(--duree) var(--ease);
  }

  .crans span.on {
    background: var(--blanc-40);
  }

  .crans.vise span.on {
    background: var(--texte);
  }

  /* ── Le détail, sa propre carte sous le menu ───────────────────── */

  .detail {
    padding: calc(0.5 * var(--u)) calc(0.5 * var(--u)) calc(1.3 * var(--u));
  }

  .detail-titre {
    margin: 0 0 calc(0.8 * var(--u));
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .description,
  .resultat {
    margin: 0 calc(1.2 * var(--u));
    font-size: calc(1.4 * var(--t));
    line-height: 1.5;
    color: var(--blanc-62);
    white-space: pre-line;
  }

  .resultat {
    margin-top: calc(0.6 * var(--u));
    color: var(--vert-menu);
  }

  .resultat.echec {
    color: var(--rouge-menu);
  }
</style>
