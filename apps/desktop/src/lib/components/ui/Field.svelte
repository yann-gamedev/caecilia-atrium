<!-- Label, helper, dan error untuk kontrol form. Dipakai komponen form, bukan halaman. -->
<script lang="ts">
  import type { Snippet } from 'svelte';

  type ControlAttributes = {
    id: string;
    'aria-describedby': string | undefined;
    'aria-invalid': true | undefined;
  };

  type Props = {
    label: string;
    helper?: string;
    error?: string;
    /** Kontrol di samping label, untuk checkbox dan toggle. */
    inline?: boolean;
    /** Label di kiri dan kontrol di kanan, untuk baris pengaturan. */
    row?: boolean;
    control: Snippet<[ControlAttributes]>;
  };

  let { label, helper, error, inline = false, row = false, control }: Props = $props();

  const id = $props.id();
  const message = $derived(error || helper);
</script>

<div class={['field', { inline: inline && !row, row, invalid: error }]}>
  <label for={id}>{label}</label>
  {@render control({
    id,
    'aria-describedby': message ? `${id}-message` : undefined,
    'aria-invalid': error ? true : undefined,
  })}
  {#if message}<p id="{id}-message">{message}</p>{/if}
</div>

<style>
  .field {
    display: grid;
    gap: var(--space-1);
    min-width: 0;
  }

  label {
    color: var(--text);
    font: var(--type-label);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font: var(--type-caption);
  }

  .invalid p {
    color: var(--negative);
  }

  .inline {
    grid-template-columns: auto 1fr;
    align-items: center;
    column-gap: var(--space-2);

    & label {
      grid-column: 2;
      grid-row: 1;
      font: var(--type-body);
    }

    & p {
      grid-column: 2;
    }
  }

  .row {
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    column-gap: var(--space-6);

    & label {
      grid-column: 1;
      grid-row: 1;
      font: var(--type-body);
    }

    & > :global(:is(input, select)) {
      grid-column: 2;
      grid-row: 1 / span 2;
    }

    &:not(:has(p)) > :global(:is(input, select)) {
      grid-row: 1;
    }
  }

  .field :global(.control) {
    width: 100%;
    height: 36px;
    padding: 0 var(--space-3);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-sunken);
    color: var(--text);
    transition: border-color var(--dur-fast) var(--ease);
  }

  .field :global(textarea.control) {
    height: auto;
    padding-block: var(--space-2);
    resize: vertical;
  }

  /* --text-tertiary di atas --surface-sunken terang hanya 2.94:1. */
  .field :global(.control::placeholder) {
    color: var(--text-secondary);
    opacity: 1;
  }

  .invalid :global(.control) {
    border-color: var(--negative);
  }

  .field :global(.control:disabled) {
    border-color: var(--border);
    color: var(--text-tertiary);
    cursor: not-allowed;
  }

  /* Bukan `:disabled` saja, karena placeholder Select adalah <option disabled>. */
  .field:has(:global(:is(input, select, textarea):disabled)) label {
    color: var(--text-tertiary);
  }
</style>
