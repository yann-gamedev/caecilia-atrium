<script lang="ts">
  import Settings from '@lucide/svelte/icons/settings';

  import EmptyState from '../../lib/components/ui/EmptyState.svelte';
  import { id } from '../../lib/i18n/id';
</script>

<svelte:head>
  <title>{id.nav.settings} · {id.appName}</title>
</svelte:head>

<h1>{id.nav.settings}</h1>
<EmptyState icon={Settings} title={id.placeholder.title} description={id.placeholder.settings} />
