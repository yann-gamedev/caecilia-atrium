<script lang="ts">
  import House from '@lucide/svelte/icons/house';

  import EmptyState from '../lib/components/ui/EmptyState.svelte';
  import { id } from '../lib/i18n/id';
</script>

<svelte:head>
  <title>{id.nav.home} · {id.appName}</title>
</svelte:head>

<h1>{id.nav.home}</h1>
<EmptyState icon={House} title={id.placeholder.title} description={id.placeholder.home} />
