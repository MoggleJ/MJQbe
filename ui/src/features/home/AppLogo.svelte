<script lang="ts">
  import type { AppLogo } from '../../lib/catalog/types';

  /** `size` en multiple de `--icon-size` (1 = taille réglée par l'utilisateur). */
  let { logo, scale = 1 }: { logo: AppLogo; scale?: number } = $props();
</script>

<span class="logo" style:--s={scale} style:background={logo.bg} style:color={logo.fg} aria-hidden="true">
  {#if logo.kind === 'brand'}
    <svg viewBox="0 0 24 24"><path d={logo.path} fill="currentColor" /></svg>
  {:else if logo.kind === 'glyph'}
    <svg viewBox="0 0 24 24">
      <path
        d={logo.path}
        fill="none"
        stroke="currentColor"
        stroke-width="1.8"
        stroke-linecap="round"
        stroke-linejoin="round"
      />
    </svg>
  {:else}
    <span class="text">{logo.text}</span>
  {/if}
</span>

<style>
  .logo {
    --size: calc(var(--icon-size, 48px) * var(--s));
    display: inline-flex;
    flex-shrink: 0;
    align-items: center;
    justify-content: center;
    width: var(--size);
    height: var(--size);
    border-radius: calc(var(--size) / 4.2);
  }
  svg {
    width: 56%;
    height: 56%;
  }
  .text {
    font-weight: 700;
    font-size: calc(var(--size) * 0.42);
    line-height: 1;
  }
</style>
