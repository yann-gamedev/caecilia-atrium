<script lang="ts" generics="T extends string">
  import type { HTMLSelectAttributes } from 'svelte/elements';

  import Field from './Field.svelte';

  type Props = Omit<HTMLSelectAttributes, 'id' | 'value' | 'class' | 'multiple'> & {
    label: string;
    helper?: string;
    error?: string;
    /** Label di kiri dan kontrol di kanan, untuk baris pengaturan. */
    row?: boolean;
    options: readonly { value: T; label: string; disabled?: boolean }[];
    /** Tampil saat `value` masih `''`. */
    placeholder?: string;
    value?: T | '';
  };

  let {
    label,
    helper,
    error,
    row = false,
    options,
    placeholder,
    value = $bindable(''),
    ...rest
  }: Props = $props();
</script>

<Field {label} {helper} {error} {row}>
  {#snippet control(attributes)}
    <select {...rest} {...attributes} class="control" bind:value>
      {#if placeholder}<option value="" disabled>{placeholder}</option>{/if}
      {#each options as option (option.value)}
        <option value={option.value} disabled={option.disabled}>{option.label}</option>
      {/each}
    </select>
  {/snippet}
</Field>
