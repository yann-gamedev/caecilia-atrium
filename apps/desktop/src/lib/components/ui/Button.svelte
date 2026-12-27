<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  type Props = HTMLButtonAttributes & {
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
    size?: 'sm' | 'md' | 'lg';
    loading?: boolean;
    children: Snippet;
  };

  let {
    variant = 'secondary',
    size = 'md',
    loading = false,
    type = 'button',
    onclick,
    children,
    ...rest
  }: Props = $props();

  // `disabled` akan melepas fokus keyboard, jadi saat loading klik ditahan di sini.
  const handleClick: HTMLButtonAttributes['onclick'] = (event) => {
    if (loading) {
      event.preventDefault();
      return;
    }
    onclick?.(event);
  };
</script>

<button
  {...rest}
  {type}
  class={['button', variant, size]}
  aria-busy={loading || undefined}
  aria-disabled={loading || undefined}
  onclick={handleClick}
>
  {#if loading}<span class="spinner" aria-hidden="true"></span>{/if}
  {@render children()}
</button>

<style>
  .button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    height: 36px;
    padding: 0 var(--space-4);
    border: 1px solid transparent;
    border-radius: var(--radius-md);
    font: var(--type-body-strong);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background-color var(--dur-fast) var(--ease),
      border-color var(--dur-fast) var(--ease),
      transform var(--dur-fast) var(--ease);
  }

  .sm {
    height: 32px;
    padding: 0 var(--space-3);
    border-radius: var(--radius-sm);
    font: var(--type-label);
    font-variant-numeric: tabular-nums;
  }

  .lg {
    height: 44px;
    padding: 0 var(--space-5);
  }

  .primary {
    background: var(--accent-solid);
    color: var(--on-accent);
  }

  .secondary {
    background: var(--surface-sunken);
    border-color: var(--border);
    color: var(--text);
  }

  .ghost {
    background: transparent;
    color: var(--text);
  }

  .danger {
    background: var(--negative-tint);
    color: var(--negative);
  }

  .button:not(:disabled, [aria-disabled='true']) {
    &.primary:hover {
      background: var(--accent-solid-hover);
    }

    &.secondary:hover {
      background: var(--border);
    }

    &.ghost:hover {
      background: var(--surface-sunken);
    }

    &.danger:hover {
      border-color: var(--negative);
    }

    &:active {
      transform: scale(0.98);
    }
  }

  .button:disabled {
    background: var(--surface-sunken);
    border-color: transparent;
    color: var(--text-tertiary);
    cursor: not-allowed;
  }

  .button[aria-disabled='true'] {
    cursor: progress;
  }

  .spinner {
    width: 14px;
    height: 14px;
    border: 2px solid currentColor;
    border-top-color: transparent;
    border-radius: var(--radius-full);
    animation: spin 800ms linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
