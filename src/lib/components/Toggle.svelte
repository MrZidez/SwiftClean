<script lang="ts">
  import { audio } from '../stores/audio.svelte';

  let {
    checked,
    disabled = false,
    label = '',
    onChange,
  }: {
    checked: boolean;
    disabled?: boolean;
    label?: string;
    onChange?: (next: boolean) => void | Promise<void>;
  } = $props();

  function click() {
    if (disabled) return;
    audio.sfx('toggle');
    onChange?.(!checked);
  }
</script>

<button
  type="button"
  class="switch"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  title={label}
  {disabled}
  onclick={click}
></button>
