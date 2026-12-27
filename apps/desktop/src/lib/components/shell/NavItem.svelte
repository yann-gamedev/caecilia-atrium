<script lang="ts">
  import type { LucideIcon } from '@lucide/svelte';
  import { resolve } from '$app/paths';
  import type { RouteId } from '$app/types';

  type Props = { href: RouteId; label: string; icon: LucideIcon; active: boolean };

  let { href, label, icon: Icon, active }: Props = $props();
</script>

<a href={resolve(href)} aria-current={active ? 'page' : undefined}>
  <Icon size={18} aria-hidden="true" />
  {label}
</a>

<style>
  a {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    height: 36px;
    padding: 0 var(--space-3);
    border-radius: 10px;
    color: var(--text);
    font: var(--type-label);
    text-decoration: none;
    transition: background-color var(--dur-fast) var(--ease);
  }

  a:hover {
    background: var(--border);
  }

  /* Label tetap --text: --accent di atas --accent-tint hanya 4.12:1 di tema terang. */
  a[aria-current] {
    background: var(--accent-tint);
  }

  a[aria-current] :global(svg) {
    color: var(--accent);
  }
</style>
