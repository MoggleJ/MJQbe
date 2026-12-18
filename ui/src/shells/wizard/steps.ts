/** Les 8 étapes de l'assistant de premier démarrage (docs/04-specs-ux.md). */
export const STEPS = ['language', 'network', 'remote', 'server', 'majordome', 'admin', 'theme', 'done'] as const;
export type Step = (typeof STEPS)[number];

export function stepIndex(step: Step): number {
  return STEPS.indexOf(step);
}

/** Étape suivante ; reste sur la dernière. */
export function nextStep(step: Step): Step {
  return STEPS[Math.min(STEPS.length - 1, stepIndex(step) + 1)];
}

/** Étape précédente ; reste sur la première. */
export function prevStep(step: Step): Step {
  return STEPS[Math.max(0, stepIndex(step) - 1)];
}

/** Réponse à « Configurer un Majordome ? » : `null` tant qu'on n'a pas répondu. */
export type MajordomeChoice = 'yes' | 'no' | null;
