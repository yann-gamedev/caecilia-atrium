<!-- Satu baris di halaman Pengaturan. Beri `label` hanya jika kontrolnya tidak menampilkan label. -->
<script lang="ts">
  import type { Snippet } from 'svelte';

  let { label, children }: { label?: string; children: Snippet } = $props();
</script>

<div class={['row', { labelled: label }]}>
  <!-- Kontrolnya sudah punya nama untuk pembaca layar. -->
  {#if label}<span aria-hidden="true">{label}</span>{/if}
  {@render children()}
</div>

<style>
  .row {
    min-height: 60px;
    padding: var(--space-3) 0;
    align-content: center;
  }

  .row:not(:last-child) {
    border-bottom: 1px solid var(--border);
  }

  .labelled {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2) var(--space-6);
  }
</style>
