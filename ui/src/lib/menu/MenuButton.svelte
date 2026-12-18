<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import { toggleMenu } from './menu.svelte';
</script>

<!-- À placer en haut à gauche de la barre de l'accueil. -->
<button class="menu-btn" data-focusable aria-label={t('nav.menu')} onclick={toggleMenu}>
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 6h18M3 12h18M3 18h18" /></svg>
</button>

<style>
  .menu-btn {
    display: grid;
    place-items: center;
    width: 2.6em;
    height: 2.6em;
    border: 0;
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--text);
    cursor: pointer;
  }
  svg {
    width: 1.4em;
    height: 1.4em;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
  }
</style>
