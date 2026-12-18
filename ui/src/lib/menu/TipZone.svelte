<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import { nextTip, TIP_COUNT, tipKey } from './tips';

  let index = $state(0);
</script>

<!-- Hauteur fixe : changer d'astuce ne déplace jamais un autre bouton, même en XL. -->
<button class="tip" data-focusable onclick={() => (index = nextTip(index, TIP_COUNT))}>
  <span class="label">{t('menu.tipLabel')}</span>
  <span class="text">{t(tipKey(index))}</span>
</button>

<style>
  .tip {
    display: flex;
    flex-direction: column;
    gap: 0.3em;
    width: 100%;
    height: 7.5em;
    flex: none;
    overflow: hidden;
    padding: 0.7em 0.9em;
    border: 1px dashed var(--text-dim);
    border-radius: var(--radius);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 0.85em;
    text-align: left;
    cursor: pointer;
  }
  .label {
    color: var(--text-dim);
    font-size: 0.85em;
    text-transform: uppercase;
  }
  .text {
    display: -webkit-box;
    -webkit-line-clamp: 4;
    line-clamp: 4;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
</style>
