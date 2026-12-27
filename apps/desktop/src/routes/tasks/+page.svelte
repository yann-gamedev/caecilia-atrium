<script lang="ts">
  import ListChecks from '@lucide/svelte/icons/list-checks';

  import EmptyState from '../../lib/components/ui/EmptyState.svelte';
  import { id } from '../../lib/i18n/id';
</script>

<svelte:head>
  <title>{id.nav.tasks} · {id.appName}</title>
</svelte:head>

<h1>{id.nav.tasks}</h1>
<EmptyState icon={ListChecks} title={id.placeholder.title} description={id.placeholder.tasks} />
