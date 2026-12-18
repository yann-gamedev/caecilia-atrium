<script lang="ts">
  import '../app.css';
  import type { Snippet } from 'svelte';
  import { onMount } from 'svelte';
  import { getStartupDbStatus } from '../lib/api/app';
  import StartupError from '../lib/components/StartupError.svelte';
  import { startupError } from '../lib/i18n/id';
  import type { DbStatus } from '../lib/types/app';

  let { children }: { children: Snippet } = $props();

  let db = $state<DbStatus | null>(null);
  let retrying = $state(false);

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

{#if db === null}
  <p aria-live="polite">{startupError.loading}</p>
{:else if db === 'ok'}
  {@render children()}
{:else}
  <StartupError status={db} {retrying} onretry={retry} />
{/if}
