/**
 * Couche d'entrée unique : touches clavier → actions de télécommande.
 *
 * Aujourd'hui le clavier du PC de dev ; en M4 la télécommande IR, décodée par
 * le noyau (gpio-ir + ir-keytable), arrive aussi sous forme de touches
 * clavier. Rien d'autre dans l'interface ne lit `event.key` pour naviguer.
 */
import type { Direction } from './spatial';

export type RemoteAction = Direction | 'ok' | 'back' | 'home';

const KEYMAP: Record<string, RemoteAction> = {
  ArrowUp: 'up',
  ArrowDown: 'down',
  ArrowLeft: 'left',
  ArrowRight: 'right',
  Enter: 'ok',
  ' ': 'ok',
  Escape: 'back',
  Backspace: 'back',
  BrowserBack: 'back',
  GoBack: 'back',
  Home: 'home',
  BrowserHome: 'home',
  F1: 'home',
};

export interface KeyContext {
  /** Le focus est dans un champ de saisie texte. */
  inTextField: boolean;
  /** Position du curseur et longueur du texte, si champ de saisie. */
  caret?: { start: number; end: number; length: number };
}

/**
 * Action de télécommande pour une touche, ou `null` si la touche doit garder
 * son effet normal (taper du texte, déplacer le curseur dans un champ…).
 */
export function actionForKey(key: string, ctx: KeyContext): RemoteAction | null {
  const action = KEYMAP[key];
  if (!action) return null;
  if (!ctx.inTextField) return action;

  // Dans un champ : espace et retour arrière écrivent, les flèches
  // gauche/droite déplacent le curseur tant qu'il n'est pas au bord.
  if (key === ' ' || key === 'Backspace') return null;
  if (key === 'Home') return null;
  const caret = ctx.caret;
  if (caret && caret.start === caret.end) {
    if (action === 'left' && caret.start > 0) return null;
    if (action === 'right' && caret.end < caret.length) return null;
  }
  return action;
}
