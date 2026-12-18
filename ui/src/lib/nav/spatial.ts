/**
 * Navigation spatiale : choisir l'élément voisin dans une direction.
 *
 * Fonction pure, sans DOM, pour être testée et réutilisée (télécommande IR
 * en M4, MJDesktop au clavier). Les rectangles sont en coordonnées écran.
 */

export type Direction = 'up' | 'down' | 'left' | 'right';

export interface Rect {
  left: number;
  top: number;
  width: number;
  height: number;
}

/** Tolérance (px) : deux bords qui se touchent ou se chevauchent un peu restent voisins. */
const EDGE_TOLERANCE = 4;
/** Poids de l'écart latéral : on préfère l'élément aligné à l'élément proche mais décalé. */
const CROSS_WEIGHT = 2;

const right = (r: Rect) => r.left + r.width;
const bottom = (r: Rect) => r.top + r.height;

/** Écart entre deux intervalles [a1, a2] et [b1, b2] ; 0 s'ils se chevauchent. */
function gap(a1: number, a2: number, b1: number, b2: number): number {
  if (b2 < a1) return a1 - b2;
  if (b1 > a2) return b1 - a2;
  return 0;
}

/**
 * Distance pondérée de `from` vers `to` dans la direction donnée, ou `null`
 * si `to` n'est pas de ce côté.
 */
export function score(from: Rect, to: Rect, dir: Direction): number | null {
  let main: number;
  let cross: number;
  switch (dir) {
    case 'right':
      main = to.left - right(from);
      cross = gap(from.top, bottom(from), to.top, bottom(to));
      break;
    case 'left':
      main = from.left - right(to);
      cross = gap(from.top, bottom(from), to.top, bottom(to));
      break;
    case 'down':
      main = to.top - bottom(from);
      cross = gap(from.left, right(from), to.left, right(to));
      break;
    case 'up':
      main = from.top - bottom(to);
      cross = gap(from.left, right(from), to.left, right(to));
      break;
  }
  if (main < -EDGE_TOLERANCE) return null;
  return Math.max(main, 0) + cross * CROSS_WEIGHT;
}

/**
 * Index du meilleur voisin de `from` parmi `candidates` dans la direction
 * `dir`, ou -1 s'il n'y en a pas. À score égal, le premier dans l'ordre du
 * document gagne (lecture naturelle).
 */
export function pickNeighbour(from: Rect, candidates: Rect[], dir: Direction): number {
  let best = -1;
  let bestScore = Infinity;
  candidates.forEach((rect, i) => {
    if (rect === from) return;
    const s = score(from, rect, dir);
    if (s !== null && s < bestScore) {
      best = i;
      bestScore = s;
    }
  });
  return best;
}
