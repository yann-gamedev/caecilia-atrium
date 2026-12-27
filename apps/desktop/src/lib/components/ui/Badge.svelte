<script lang="ts">
  import type { Snippet } from 'svelte';

  type Props = {
    tone?: 'neutral' | 'accent' | 'positive' | 'negative' | 'warning';
    children: Snippet;
  };

  let { tone = 'neutral', children }: Props = $props();
</script>

<span class={['badge', tone]}>{@render children()}</span>

<style>
  .badge {
    --dot: var(--text-secondary);

    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 2px var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--surface-sunken);
    /* Warna tone di atas tint-nya tidak selalu mencapai 4.5:1, jadi teks tetap --text. */
    color: var(--text);
    font: var(--type-caption);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .badge::before {
    width: 6px;
    height: 6px;
    border-radius: var(--radius-full);
    background: var(--dot);
    content: '';
  }

  .accent {
    --dot: var(--accent);
    background: var(--accent-tint);
  }

  .positive {
    --dot: var(--positive);
    background: var(--positive-tint);
  }

  .negative {
    --dot: var(--negative);
    background: var(--negative-tint);
  }

  .warning {
    --dot: var(--warning);
    background: var(--warning-tint);
  }
</style>
