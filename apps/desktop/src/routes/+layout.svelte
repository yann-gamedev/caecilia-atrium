<script lang="ts">
  import '../app.css';
  import type { Snippet } from 'svelte';
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { getStartupDbStatus } from '../lib/api/app';
  import StartupError from '../lib/components/StartupError.svelte';
  import ToastHost from '../lib/components/ui/ToastHost.svelte';
  import { id } from '../lib/i18n/id';
  import type { DbStatus } from '../lib/types/app';

  let { children }: { children: Snippet } = $props();

  let db = $state<DbStatus | null>(null);
  let retrying = $state(false);

  // Halaman /dev/* tidak butuh DB, jadi bisa dibuka lewat `vite dev` tanpa Tauri.
  const isDevPage = $derived(import.meta.env.DEV && page.url.pathname.startsWith('/dev/'));

  async function checkStatus() {
    db = await getStartupDbStatus();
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
{:else if db === null}
  <p aria-live="polite">{id.startupError.loading}</p>
{:else if db === 'ok'}
  {@render children()}
{:else}
  <StartupError status={db} {retrying} onretry={retry} />
{/if}

<ToastHost />
