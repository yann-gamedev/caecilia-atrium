<script lang="ts">
  import type { HTMLTextareaAttributes } from 'svelte/elements';

  import Field from './Field.svelte';

  type Props = Omit<HTMLTextareaAttributes, 'id' | 'value' | 'class'> & {
    label: string;
    helper?: string;
    error?: string;
    value?: string;
  };

  let { label, helper, error, rows = 3, value = $bindable(''), ...rest }: Props = $props();
</script>

<Field {label} {helper} {error}>
  {#snippet control(attributes)}
    <textarea {...rest} {...attributes} {rows} class="control" bind:value></textarea>
  {/snippet}
</Field>
