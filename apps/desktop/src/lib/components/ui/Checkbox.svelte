<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  import Field from './Field.svelte';

  type Props = Omit<HTMLInputAttributes, 'id' | 'type' | 'checked' | 'class'> & {
    label: string;
    helper?: string;
    error?: string;
    checked?: boolean;
  };

  let { label, helper, error, checked = $bindable(false), ...rest }: Props = $props();
</script>

<Field {label} {helper} {error} inline>
  {#snippet control(attributes)}
    <input {...rest} {...attributes} type="checkbox" bind:checked />
  {/snippet}
</Field>

<style>
  input {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent-solid);
  }
</style>
