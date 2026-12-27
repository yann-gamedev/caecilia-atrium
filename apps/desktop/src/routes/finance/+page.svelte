<script lang="ts">
  import Wallet from '@lucide/svelte/icons/wallet';

  import EmptyState from '../../lib/components/ui/EmptyState.svelte';
  import { id } from '../../lib/i18n/id';
</script>

<svelte:head>
  <title>{id.nav.finance} · {id.appName}</title>
</svelte:head>

<h1>{id.nav.finance}</h1>
<EmptyState icon={Wallet} title={id.placeholder.title} description={id.placeholder.finance} />
