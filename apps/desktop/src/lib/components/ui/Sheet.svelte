<!-- Panel kanan untuk form dan detail. Klik di luar tidak menutup, supaya isian tidak hilang. -->
<script lang="ts">
  import X from '@lucide/svelte/icons/x';
  import type { Snippet } from 'svelte';

  import { id as text } from '../../i18n/id';
  import { focusTrap } from './focus-trap';

  type Props = {
    open: boolean;
    title: string;
    /** Dipanggil saat Esc atau tombol Tutup. Pemanggil yang mengubah `open`. */
    onclose: () => void;
    children: Snippet;
    /** Baris aksi yang tetap terlihat di bawah saat isinya digulir. */
    actions?: Snippet;
  };

  let { open, title, onclose, children, actions }: Props = $props();

  const titleId = $props.id();
  const close = () => onclose();
</script>

{#if open}
  <div class="layer">
    <div class="scrim"></div>
    <div
      class="sheet"
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
      tabindex="-1"
      {@attach focusTrap(close)}
    >
      <header>
        <h2 id={titleId}>{title}</h2>
        <button type="button" aria-label={text.sheet.close} data-dismiss onclick={close}>
          <X size={20} strokeWidth={1.75} aria-hidden="true" />
        </button>
      </header>
      <div class="body">{@render children()}</div>
      {#if actions}<footer>{@render actions()}</footer>{/if}
    </div>
  </div>
{/if}

<style>
  /* Di bawah ToastHost (100), supaya pesan gagal tetap terlihat. */
  .layer {
    position: fixed;
    inset: 0;
    z-index: 50;
    overflow: hidden;
  }

  .scrim {
    position: absolute;
    inset: 0;
    background: var(--bg);
    opacity: 0.6;
  }

  .sheet {
    position: absolute;
    inset: 0 0 0 auto;
    display: flex;
    flex-direction: column;
    width: min(480px, 100%);
    border-left: 1px solid var(--border);
    background: var(--surface-raised);
    box-shadow: var(--shadow-pop);
    color: var(--text);
    animation: slide var(--dur) var(--ease);
  }

  .sheet:focus {
    outline: none;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding: var(--space-5) var(--space-6);
  }

  h2 {
    min-width: 0;
    margin: 0;
    font: var(--type-headline);
    overflow-wrap: anywhere;
  }

  button {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease);
  }

  button:hover {
    background: var(--surface-sunken);
    color: var(--text);
  }

  .body {
    flex: 1;
    min-height: 0;
    padding: var(--space-1) var(--space-6) var(--space-6);
    overflow-y: auto;
  }

  footer {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-6);
    border-top: 1px solid var(--border);
  }

  @keyframes slide {
    from {
      transform: translateX(100%);
    }
  }
</style>
