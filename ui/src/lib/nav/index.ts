/**
 * Navigation à la télécommande pour MJTV (et au clavier pour MJDesktop).
 *
 * Contrat pour toutes les fonctionnalités :
 * - un élément atteignable porte l'attribut `data-focusable` (bouton, lien,
 *   champ) ; il doit être focusable nativement (`<button>`, `<a href>`, `<input>`)
 *   ou avoir `tabindex="0"` ;
 * - un menu ou une fenêtre par-dessus (tiroir, boîte de dialogue) porte
 *   `data-nav-trap` : tant qu'il est affiché, le focus reste dedans ;
 * - `data-nav-autofocus` désigne l'élément à focaliser en premier dans une page ;
 * - `data-nav-section` regroupe une zone (zone qui défile, barre du bas) : les
 *   flèches cherchent d'abord un voisin dans la même zone, puis ailleurs. Ainsi
 *   une rangée hors écran d'une zone qui défile passe avant la barre fixe du bas ;
 * - Retour et Accueil se gèrent avec `onRemote('back' | 'home', handler)`.
 *
 * Une seule écoute clavier pour toute l'application : voir `startNavigation`.
 */
import { actionForKey, type RemoteAction } from './keys';
import { pickNeighbour, type Direction } from './spatial';

export type { RemoteAction } from './keys';
export type { Direction, Rect } from './spatial';

export const FOCUSABLE = '[data-focusable]:not([disabled]):not([aria-hidden="true"])';

type Handler = () => boolean | void;
const handlers: Record<'ok' | 'back' | 'home', Handler[]> = { ok: [], back: [], home: [] };

/**
 * Abonne un gestionnaire à Retour, Accueil ou OK. Le dernier abonné passe en
 * premier ; renvoyer `false` laisse la main au précédent. Renvoie la fonction
 * de désabonnement (à appeler dans le `$effect` de nettoyage du composant).
 */
export function onRemote(action: 'ok' | 'back' | 'home', handler: Handler): () => void {
  handlers[action].push(handler);
  return () => {
    const list = handlers[action];
    const i = list.lastIndexOf(handler);
    if (i >= 0) list.splice(i, 1);
  };
}

/** Lance les gestionnaires d'une action ; vrai si l'un l'a prise en charge. */
export function emit(action: 'ok' | 'back' | 'home'): boolean {
  const list = handlers[action];
  for (let i = list.length - 1; i >= 0; i--) {
    if (list[i]() !== false) return true;
  }
  return false;
}

/** Zone de navigation active : le dernier `data-nav-trap` affiché, sinon tout le document. */
function scope(root: ParentNode): ParentNode {
  const traps = root.querySelectorAll<HTMLElement>('[data-nav-trap]');
  return traps.length ? traps[traps.length - 1] : root;
}

function visible(el: HTMLElement): boolean {
  const r = el.getBoundingClientRect();
  return r.width > 0 && r.height > 0;
}

/** Éléments atteignables dans la zone active, dans l'ordre du document. */
export function focusables(root: ParentNode = document): HTMLElement[] {
  return [...scope(root).querySelectorAll<HTMLElement>(FOCUSABLE)].filter(visible);
}

function focusEl(el: HTMLElement): void {
  el.focus({ preventScroll: true });
  el.scrollIntoView?.({ block: 'nearest', inline: 'nearest' });
}

/** Focalise l'élément `data-nav-autofocus`, sinon le premier atteignable. */
export function focusFirst(root: ParentNode = document): boolean {
  const zone = scope(root);
  const preferred = zone.querySelector<HTMLElement>(`[data-nav-autofocus]${FOCUSABLE}`);
  const el = preferred && visible(preferred) ? preferred : focusables(root)[0];
  if (!el) return false;
  focusEl(el);
  return true;
}

/** Déplace le focus vers le voisin dans `dir`. Vrai si le focus a bougé. */
export function move(dir: Direction, root: ParentNode = document): boolean {
  const list = focusables(root);
  const active = document.activeElement as HTMLElement | null;
  if (!active || !list.includes(active)) return focusFirst(root);
  const section = active.closest('[data-nav-section]');
  if (section) {
    const local = list.filter((el) => section.contains(el));
    const pick = neighbour(active, local, dir);
    if (pick) {
      focusEl(pick);
      return true;
    }
  }
  const next = neighbour(active, list, dir);
  if (!next) return false;
  focusEl(next);
  return true;
}

function neighbour(from: HTMLElement, list: HTMLElement[], dir: Direction): HTMLElement | null {
  const rects = list.map((el) => el.getBoundingClientRect());
  const i = pickNeighbour(rects[list.indexOf(from)], rects, dir);
  return i >= 0 ? list[i] : null;
}

function isTextField(el: Element | null): el is HTMLInputElement | HTMLTextAreaElement {
  if (el instanceof HTMLTextAreaElement) return true;
  if (!(el instanceof HTMLInputElement)) return false;
  return ['text', 'search', 'email', 'password', 'url', 'tel', 'number', ''].includes(el.type);
}

function handleAction(action: RemoteAction, root: ParentNode): boolean {
  switch (action) {
    case 'up':
    case 'down':
    case 'left':
    case 'right':
      move(action, root);
      return true;
    case 'ok': {
      if (emit('ok')) return true;
      const active = document.activeElement as HTMLElement | null;
      if (active && active.matches(FOCUSABLE) && !isTextField(active)) {
        active.click();
        return true;
      }
      return false;
    }
    case 'back':
    case 'home':
      return emit(action);
  }
}

/**
 * Installe l'unique écoute clavier. À appeler une fois par la coque (TV ou
 * bureau). Renvoie la fonction d'arrêt.
 */
export function startNavigation(root: ParentNode = document): () => void {
  const onKey = (event: KeyboardEvent) => {
    if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) return;
    const target = document.activeElement;
    const text = isTextField(target);
    const caret =
      text && target.selectionStart !== null && target.selectionEnd !== null
        ? { start: target.selectionStart, end: target.selectionEnd, length: target.value.length }
        : undefined;
    const action = actionForKey(event.key, { inTextField: text, caret });
    if (action && handleAction(action, root)) event.preventDefault();
  };
  window.addEventListener('keydown', onKey);
  return () => window.removeEventListener('keydown', onKey);
}
