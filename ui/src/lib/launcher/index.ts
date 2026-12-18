/**
 * Point d'entrée unique pour ouvrir une app du catalogue.
 *
 * L'accueil appelle `launchApp(app)` sans savoir comment l'app s'ouvre.
 * #9 enregistre le vrai lanceur (fenêtre plein écran pour `web`, Chromium
 * pour `web-drm`, retour par la touche Accueil) avec `setLauncher`.
 */
import type { CatalogApp } from '../catalog/types';

export type Launcher = (app: CatalogApp) => Promise<void> | void;

const listeners = new Set<(app: CatalogApp) => void>();
let launcher: Launcher | null = null;

export function setLauncher(next: Launcher | null): void {
  launcher = next;
}

/** Être prévenu de chaque lancement (Ma conso #27, journal #20…). */
export function onLaunch(listener: (app: CatalogApp) => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** Ouvre l'app. Renvoie `false` si aucun lanceur n'est encore installé. */
export async function launchApp(app: CatalogApp): Promise<boolean> {
  listeners.forEach((listener) => listener(app));
  if (!launcher) return false;
  await launcher(app);
  return true;
}
