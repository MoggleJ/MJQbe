/** Astuces : uniquement des clés de traduction (`menu.tips.<n>`), jamais de texte en dur. */
export const TIP_COUNT = 6;

/** Astuce suivante, en boucle. Une valeur invalide revient à la première. */
export function nextTip(current: number, count: number = TIP_COUNT): number {
  if (!Number.isInteger(current) || current < 0 || count <= 0) return 0;
  return (current + 1) % count;
}

export const tipKey = (index: number): string => `menu.tips.${index}`;
