<!-- Untuk konfirmasi. Taruh aksi yang aman lebih dulu, karena fokus awal jatuh di sana. -->
<script lang="ts">
  import type { Snippet } from 'svelte';

  import { focusTrap } from './focus-trap';

  type Props = {
    open: boolean;
    title: string;
    /** Dipanggil saat Esc. Pemanggil yang mengubah `open`. */
    onclose: () => void;
    children: Snippet;
    actions: Snippet;
  };

  let { open, title, onclose, children, actions }: Props = $props();

  const id = $props.id();
  const close = () => onclose();
</script>

{#if open}
  <div class="layer">
    <div class="scrim"></div>
    <div
      class="dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="{id}-title"
      aria-describedby="{id}-body"
      tabindex="-1"
      {@attach focusTrap(close)}
    >
      <h2 id="{id}-title">{title}</h2>
      <div class="body" id="{id}-body">{@render children()}</div>
      <footer>{@render actions()}</footer>
    </div>
  </div>
{/if}

<style>
  /* Di bawah ToastHost (100), supaya pesan gagal tetap terlihat. */
  .layer {
    position: fixed;
    inset: 0;
    z-index: 50;
    /* Bukan grid: tinggi barisnya ikut isi, sehingga max-height dialog tidak berlaku. */
    display: flex;
    align-items: center;
    justify-content: center;
    padding: var(--space-6);
  }

  .scrim {
    position: absolute;
    inset: 0;
    background: var(--bg);
    opacity: 0.6;
  }

  .dialog {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    width: min(440px, 100%);
    max-height: 100%;
    padding: var(--space-6);
    border: 1px solid var(--border);
    border-radius: var(--radius-xl);
    background: var(--surface-raised);
    box-shadow: var(--shadow-pop);
    color: var(--text);
    animation: appear var(--dur) var(--ease);
  }

  .dialog:focus {
    outline: none;
  }

  h2 {
    margin: 0;
    font: var(--type-headline);
    overflow-wrap: anywhere;
  }

  .body {
    min-height: 0;
    overflow-y: auto;
    overflow-wrap: anywhere;
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-3);
  }

  @keyframes appear {
    from {
      opacity: 0;
      transform: scale(0.98);
    }
  }
</style>
