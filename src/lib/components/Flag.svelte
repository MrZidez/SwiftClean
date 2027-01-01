<script lang="ts">
  import { FLAGS } from '../../i18n/i18n.svelte';
  import type { LangCode } from '../types';

  let { code, height = 18 }: { code: LangCode; height?: number } = $props();
</script>

<img
  class="flag"
  src={FLAGS[code]}
  alt=""
  draggable="false"
  style="height: {height}px; width: {Math.round(height * 1.4)}px"
/>

<style>
  .flag {
    display: inline-block;
    object-fit: cover;
    border-radius: calc(var(--radius-sm) * 0.45);
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.35);
    flex: none;
    vertical-align: middle;
    user-select: none;
  }
</style>
