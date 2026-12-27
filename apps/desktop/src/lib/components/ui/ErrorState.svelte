<script lang="ts">
  import CircleExclamationPoint from '@lucide/svelte/icons/circle-exclamation-point';

  import { id } from '../../i18n/id';
  import type { AppErrorDTO } from '../../types/error';
  import Button from './Button.svelte';

  type Props = {
    error: AppErrorDTO;
    /** Tombol Coba lagi tampil jika galatnya `retryable`. */
    onretry?: () => void;
    retrying?: boolean;
  };

  let { error, onretry, retrying = false }: Props = $props();

  const text = id.errorState;
</script>

<div class="error">
  <div class="message" role="alert">
    <span class="icon"><CircleExclamationPoint size={32} aria-hidden="true" /></span>
    <p>{error.message}</p>
  </div>
  {#if error.retryable && onretry}
    <Button loading={retrying} onclick={onretry}>{retrying ? text.retrying : text.retry}</Button>
  {/if}
</div>

<style>
  .error,
  .message {
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .error {
    gap: var(--space-4);
    padding: var(--space-8) var(--space-6);
    text-align: center;
  }

  .message {
    gap: var(--space-3);
  }

  .icon {
    display: flex;
    color: var(--negative);
  }

  p {
    max-width: 40ch;
    margin: 0;
  }
</style>
