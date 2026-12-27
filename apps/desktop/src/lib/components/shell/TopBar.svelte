<script lang="ts">
  import { id } from '../../i18n/id';
  import type { AppStatus } from '../../types/app';

  let { status }: { status: AppStatus } = $props();

  const level = $derived.by(() => {
    const states = status.modules.filter((module) => module.enabled).map((module) => module.state);
    if (status.db !== 'ok' || states.includes('error')) return 'error';
    if (states.includes('needsAuth') || states.includes('offline')) return 'warning';
    return 'ok';
  });
  const label = $derived(id.topBar.status[level]);
</script>

<header>
  <!-- Nonaktif sampai command palette ada (T-182). -->
  <input type="search" aria-label={id.topBar.search} placeholder={id.topBar.searchHint} disabled />
  <span class={['status', level]} role="img" aria-label={label} title={label}></span>
</header>

<style>
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    height: 56px;
    padding: 0 var(--space-6);
    border-bottom: 1px solid var(--border);
    background: var(--bg);
  }

  input {
    width: min(360px, 100%);
    height: 36px;
    padding: 0 var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--surface-sunken);
    cursor: not-allowed;
  }

  input::placeholder {
    color: var(--text-secondary);
    opacity: 1;
  }

  .status {
    flex-shrink: 0;
    width: 10px;
    height: 10px;
    border-radius: var(--radius-full);
  }

  .ok {
    background: var(--positive);
  }

  .warning {
    background: var(--warning);
  }

  .error {
    background: var(--negative);
  }
</style>
