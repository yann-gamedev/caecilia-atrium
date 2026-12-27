<script lang="ts">
  import type { Snippet } from 'svelte';
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import type { RouteId } from '$app/types';

  import { onNavigate } from '../../api/navigation';
  import type { AppStatus } from '../../types/app';
  import Sidebar from './Sidebar.svelte';
  import TopBar from './TopBar.svelte';

  let { status, children }: { status: AppStatus; children: Snippet } = $props();

  onMount(() => {
    const listening = onNavigate((path) => void goto(resolve(path as RouteId)));
    return () => void listening.then((stop) => stop());
  });
</script>

<div class="shell">
  <Sidebar pathname={page.url.pathname} />
  <div class="body">
    <TopBar {status} />
    <main>
      <div class="content">{@render children()}</div>
    </main>
  </div>
</div>

<style>
  .shell {
    display: grid;
    grid-template-columns: 232px minmax(0, 1fr);
    height: 100vh;
  }

  .body {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    min-height: 0;
  }

  main {
    overflow-y: auto;
  }

  .content {
    max-width: 1280px;
    padding: var(--space-6);
  }
</style>
