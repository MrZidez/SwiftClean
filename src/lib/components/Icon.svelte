<script lang="ts">
  import { ICONS } from '../icons';

  let {
    name,
    size = 18,
    stroke = 1.8,
    class: cls = '',
  }: { name: string; size?: number; stroke?: number; class?: string } = $props();

  const markup = $derived(ICONS[name] ?? ICONS.info);
</script>

<svg
  class={cls}
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {@html markup}
</svg>

<style>
  svg {
    flex: none;
    display: block;
  }
</style>
