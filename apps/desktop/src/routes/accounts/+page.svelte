<script lang="ts">
  import UserRound from '@lucide/svelte/icons/user-round';

  import EmptyState from '../../lib/components/ui/EmptyState.svelte';
  import { id } from '../../lib/i18n/id';
</script>

<svelte:head>
  <title>{id.nav.accounts} · {id.appName}</title>
</svelte:head>

<h1>{id.nav.accounts}</h1>
<EmptyState icon={UserRound} title={id.placeholder.title} description={id.placeholder.accounts} />
