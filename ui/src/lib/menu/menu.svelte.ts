/** État ouvert/fermé du tiroir, partagé entre le bouton (barre du haut) et le tiroir (coque). */
const state = $state({ open: false });
export const menuOpen = (): boolean => state.open;
export const openMenu = (): void => void (state.open = true);
export const closeMenu = (): void => void (state.open = false);
export const toggleMenu = (): void => void (state.open = !state.open);
