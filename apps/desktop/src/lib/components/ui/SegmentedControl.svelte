<!-- Radio native: panah, Tab, dan satu titik fokus per grup ditangani browser. -->
<script lang="ts" generics="T extends string">
  type Props = {
    /** Nama grup untuk pembaca layar. */
    label: string;
    options: readonly { value: T; label: string }[];
    error?: string;
    disabled?: boolean;
    value?: T;
  };

  let { label, options, error, disabled = false, value = $bindable() }: Props = $props();

  const id = $props.id();
</script>

<div>
  <div
    class="group"
    role="radiogroup"
    aria-label={label}
    aria-describedby={error ? `${id}-message` : undefined}
    aria-invalid={error ? true : undefined}
  >
    {#each options as option (option.value)}
      <label>
        <input type="radio" name={id} value={option.value} {disabled} bind:group={value} />
        <span>{option.label}</span>
      </label>
    {/each}
  </div>
  {#if error}<p id="{id}-message">{error}</p>{/if}
</div>

<style>
  .group {
    display: inline-flex;
    max-width: 100%;
    padding: 2px;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--surface-sunken);
  }

  .group[aria-invalid] {
    border-color: var(--negative);
  }

  label {
    position: relative;
    min-width: 0;
  }

  input {
    position: absolute;
    inset: 0;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }

  span {
    display: block;
    padding: 6px var(--space-3);
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    font: var(--type-label);
    text-align: center;
  }

  input:checked + span {
    border-color: var(--border-strong);
    background: var(--surface-raised);
  }

  input:focus-visible + span {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  input:disabled {
    cursor: not-allowed;
  }

  input:disabled + span {
    color: var(--text-tertiary);
  }

  p {
    margin: var(--space-1) 0 0;
    color: var(--negative);
    font: var(--type-caption);
  }
</style>
