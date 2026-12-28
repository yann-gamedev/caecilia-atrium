<script lang="ts">
  import '../app.css';
  import type { Snippet } from 'svelte';
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { getStartupStatus } from '../lib/api/app';
  import { getSettings } from '../lib/api/settings';
  import AppShell from '../lib/components/shell/AppShell.svelte';
  import StartupError from '../lib/components/StartupError.svelte';
  import ToastHost from '../lib/components/ui/ToastHost.svelte';
  import { id } from '../lib/i18n/id';
  import { theme } from '../lib/stores/theme.svelte';
  import type { AppStatus } from '../lib/types/app';

  let { children }: { children: Snippet } = $props();

  let status = $state<AppStatus | null>(null);
  let retrying = $state(false);

  // Halaman /dev/* tidak butuh DB, jadi bisa dibuka lewat `vite dev` tanpa Tauri.
  const isDevPage = $derived(import.meta.env.DEV && page.url.pathname.startsWith('/dev/'));

  async function checkStatus() {
    status = await getStartupStatus();
    if (status.db !== 'ok') return;
    try {
      theme.set((await getSettings()).theme);
    } catch {
      // Tema dari shell tetap dipakai.
    }
  }

  async function retry() {
    retrying = true;
    await checkStatus();
    retrying = false;
  }

  onMount(checkStatus);
</script>

{#if isDevPage}
  {@render children()}
{:else if status === null}
  <p aria-live="polite">{id.startupError.loading}</p>
{:else if status.db === 'ok'}
  <AppShell {status}>{@render children()}</AppShell>
{:else}
  <StartupError status={status.db} {retrying} onretry={retry} />
{/if}

<ToastHost />
