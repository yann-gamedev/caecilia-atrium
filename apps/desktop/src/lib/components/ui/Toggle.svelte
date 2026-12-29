<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  import Field from './Field.svelte';

  type Props = Omit<HTMLInputAttributes, 'id' | 'type' | 'role' | 'checked' | 'class'> & {
    label: string;
    helper?: string;
    error?: string;
    /** Label di kiri dan kontrol di kanan, untuk baris pengaturan. */
    row?: boolean;
    checked?: boolean;
  };

  let { label, helper, error, row = false, checked = $bindable(false), ...rest }: Props = $props();
</script>

<Field {label} {helper} {error} {row} inline>
  {#snippet control(attributes)}
    <input {...rest} {...attributes} type="checkbox" role="switch" bind:checked />
  {/snippet}
</Field>

<style>
  input {
    position: relative;
    width: 40px;
    height: 24px;
    margin: 0;
    border-radius: var(--radius-full);
    background: var(--text-tertiary);
    appearance: none;
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease);
  }

  input::before {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    border-radius: var(--radius-full);
    background: var(--on-accent);
    content: '';
    transition: transform var(--dur-fast) var(--ease);
  }

  input:checked {
    background: var(--accent-solid);
  }

  input:checked::before {
    transform: translateX(16px);
  }

  input:disabled {
    background: var(--border-strong);
    cursor: not-allowed;
  }

  input:disabled::before {
    background: var(--surface-sunken);
  }
</style>
