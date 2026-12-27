<script lang="ts">
  import CircleExclamationPoint from '@lucide/svelte/icons/circle-exclamation-point';
  import CircleCheck from '@lucide/svelte/icons/circle-check';

  import { id } from '../../i18n/id';
  import type { ToastTone } from '../../stores/toast.svelte';

  let { tone, message }: { tone: ToastTone; message: string } = $props();

  const Icon = $derived(tone === 'error' ? CircleExclamationPoint : CircleCheck);
</script>

<div class={['toast', tone]}>
  <span class="icon"><Icon size={18} aria-hidden="true" /></span>
  <p><span class="visually-hidden">{id.toast[tone]}</span> {message}</p>
</div>

<style>
  .toast {
    position: relative;
    display: flex;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    box-shadow: var(--shadow-pop);
    color: var(--text);
    animation: enter var(--dur) var(--ease);
  }

  .icon {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    height: 20px;
  }

  .success .icon {
    color: var(--positive);
  }

  .error .icon {
    color: var(--negative);
  }

  p {
    min-width: 0;
    margin: 0;
    overflow-wrap: anywhere;
  }

  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  @keyframes enter {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
