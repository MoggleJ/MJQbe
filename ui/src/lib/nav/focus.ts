/**
 * Navigation provisoire à la télécommande : les flèches déplacent le focus
 * parmi les éléments `[data-focusable]` visibles, dans l'ordre du document.
 * Sera remplacée par la navigation spatiale de #8.
 */
export function focusables(root: ParentNode): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>('[data-focusable]')].filter(
    (el) => !el.hasAttribute('disabled') && el.getClientRects().length > 0,
  );
}

/** Index suivant ou précédent, sans boucle. */
export function nextIndex(current: number, count: number, delta: 1 | -1): number {
  if (count === 0) return -1;
  if (current < 0) return delta === 1 ? 0 : count - 1;
  return Math.min(count - 1, Math.max(0, current + delta));
}

export function moveFocus(root: ParentNode, delta: 1 | -1): void {
  const list = focusables(root);
  const at = list.indexOf(document.activeElement as HTMLElement);
  list[nextIndex(at, list.length, delta)]?.focus();
}

/** Gestionnaire `keydown` : flèches = focus, OK/Entrée = clic natif du bouton. */
export function arrowNavigation(root: ParentNode, event: KeyboardEvent): boolean {
  const delta = event.key === 'ArrowDown' || event.key === 'ArrowRight' ? 1 : event.key === 'ArrowUp' || event.key === 'ArrowLeft' ? -1 : 0;
  if (!delta) return false;
  event.preventDefault();
  moveFocus(root, delta);
  return true;
}
