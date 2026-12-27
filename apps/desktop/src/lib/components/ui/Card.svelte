<script lang="ts">
  import type { Snippet } from 'svelte';

  type Props = {
    title?: string;
    /** Aksi di kanan judul, misalnya "Lihat semua". */
    action?: Snippet;
    /** Hanya tampilan hover. Isi card tetap harus memuat link atau tombol untuk keyboard. */
    interactive?: boolean;
    children: Snippet;
  };

  let { title, action, interactive = false, children }: Props = $props();

  const titleId = $props.id();
</script>

<section class={['card', { interactive }]} aria-labelledby={title ? titleId : undefined}>
  {#if title || action}
    <header>
      {#if title}<h2 id={titleId}>{title}</h2>{/if}
      {#if action}<div class="action">{@render action()}</div>{/if}
    </header>
  {/if}
  {@render children()}
</section>

<style>
  .card {
    padding: var(--space-5);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    transition:
      background-color var(--dur-fast) var(--ease),
      border-color var(--dur-fast) var(--ease);
  }

  .interactive:hover {
    border-color: var(--border-strong);
    background: var(--surface-raised);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    margin-bottom: var(--space-4);
  }

  h2 {
    min-width: 0;
    margin: 0;
    font: var(--type-headline);
    overflow-wrap: anywhere;
  }

  .action {
    flex-shrink: 0;
    margin-left: auto;
  }
</style>
