<!-- Dipasang sekali di root layout. Live region harus sudah ada sebelum toast pertama. -->
<script lang="ts">
  import { toast } from '../../stores/toast.svelte';
  import Toast from './Toast.svelte';
</script>

<div class="host" aria-live="polite">
  {#each toast.items as item (item.id)}
    <Toast tone={item.tone} message={item.message} />
  {/each}
</div>

<style>
  .host {
    position: fixed;
    right: var(--space-6);
    bottom: var(--space-6);
    z-index: 100;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    width: min(360px, calc(100vw - 2 * var(--space-6)));
    pointer-events: none;
  }
</style>
