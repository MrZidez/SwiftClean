<script lang="ts">
  import Icon from './Icon.svelte';

  let {
    icon = 'info',
    title = '',
    desc = '',
    children,
  }: { icon?: string; title?: string; desc?: string; children?: import('svelte').Snippet } = $props();
</script>

<div class="empty">
  <div class="empty-icon"><Icon name={icon} size={24} /></div>
  <strong>{title}</strong>
  {#if desc}<p>{desc}</p>{/if}
  {@render children?.()}
</div>
