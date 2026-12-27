<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  import Field from './Field.svelte';

  type Props = Omit<HTMLInputAttributes, 'id' | 'type' | 'value' | 'class'> & {
    label: string;
    helper?: string;
    error?: string;
    /** Tanpa `number`: nominal uang memakai MoneyInput agar tidak menjadi float. */
    type?: 'text' | 'search' | 'email' | 'url' | 'date' | 'time';
    value?: string;
  };

  let { label, helper, error, value = $bindable(''), ...rest }: Props = $props();
</script>

<Field {label} {helper} {error}>
  {#snippet control(attributes)}
    <input {...rest} {...attributes} class="control" bind:value />
  {/snippet}
</Field>
