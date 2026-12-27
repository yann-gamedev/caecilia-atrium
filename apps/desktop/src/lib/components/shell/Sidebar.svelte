<script lang="ts">
  import House from '@lucide/svelte/icons/house';
  import ListChecks from '@lucide/svelte/icons/list-checks';
  import Settings from '@lucide/svelte/icons/settings';
  import UserRound from '@lucide/svelte/icons/user-round';
  import Wallet from '@lucide/svelte/icons/wallet';

  import { id } from '../../i18n/id';
  import NavItem from './NavItem.svelte';

  let { pathname }: { pathname: string } = $props();

  const items = [
    { href: '/', label: id.nav.home, icon: House },
    { href: '/finance', label: id.nav.finance, icon: Wallet },
    { href: '/tasks', label: id.nav.tasks, icon: ListChecks },
    { href: '/accounts', label: id.nav.accounts, icon: UserRound },
  ] as const;

  const isActive = (href: string) =>
    pathname === href || (href !== '/' && pathname.startsWith(`${href}/`));
</script>

<nav aria-label={id.nav.label}>
  <p>{id.appName}</p>
  {#each items as item (item.href)}
    <NavItem {...item} active={isActive(item.href)} />
  {/each}
  <div class="bottom">
    <NavItem
      href="/settings"
      label={id.nav.settings}
      icon={Settings}
      active={isActive('/settings')}
    />
  </div>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-4) var(--space-3);
    border-right: 1px solid var(--border);
    background: var(--surface-sunken);
    overflow-y: auto;
  }

  p {
    margin: 0 0 var(--space-4);
    padding: 0 var(--space-3);
    font: var(--type-headline);
  }

  .bottom {
    margin-top: auto;
  }
</style>
