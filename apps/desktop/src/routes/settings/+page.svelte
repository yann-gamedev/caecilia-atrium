<script lang="ts">
  import { onMount } from 'svelte';

  import SettingsRow from '../../lib/components/settings/SettingsRow.svelte';
  import Card from '../../lib/components/ui/Card.svelte';
  import ErrorState from '../../lib/components/ui/ErrorState.svelte';
  import SegmentedControl from '../../lib/components/ui/SegmentedControl.svelte';
  import Select from '../../lib/components/ui/Select.svelte';
  import Skeleton from '../../lib/components/ui/Skeleton.svelte';
  import Toggle from '../../lib/components/ui/Toggle.svelte';
  import { id } from '../../lib/i18n/id';
  import { SettingsStore } from '../../lib/stores/settings.svelte';

  const text = id.settings;
  const store = new SettingsStore();
  const settings = $derived(store.current);

  const themes = [
    { value: 'system', label: text.themes.system },
    { value: 'light', label: text.themes.light },
    { value: 'dark', label: text.themes.dark },
  ] as const;
  const weekStarts = [
    { value: '1', label: text.weekStarts.monday },
    { value: '7', label: text.weekStarts.sunday },
  ] as const;

  // Nama tersimpan bisa tidak ada di daftar browser, misalnya alias zona waktu.
  const timezones = $derived(
    [...new Set([...Intl.supportedValuesOf('timeZone'), settings?.timezone ?? 'UTC'])]
      .sort()
      .map((name) => ({ value: name, label: name.replaceAll('_', ' ') })),
  );

  onMount(() => store.load());
</script>

<svelte:head>
  <title>{id.nav.settings} · {id.appName}</title>
</svelte:head>

<div class="page">
  <h1>{id.nav.settings}</h1>

  <Card title={text.general}>
    {#if settings}
      <SettingsRow label={text.theme}>
        <SegmentedControl
          label={text.theme}
          options={themes}
          bind:value={() => settings.theme, (value) => store.change('theme', value)}
        />
      </SettingsRow>
      <SettingsRow>
        <Toggle
          row
          label={text.autostart}
          bind:checked={() => settings.autostart, (value) => store.change('autostart', value)}
        />
      </SettingsRow>
      <SettingsRow>
        <Toggle
          row
          label={text.startMinimized}
          helper={text.startMinimizedHelper}
          bind:checked={
            () => settings.startMinimizedToTray,
            (value) => store.change('startMinimizedToTray', value)
          }
        />
      </SettingsRow>
      <SettingsRow>
        <Toggle
          row
          label={text.closeToTray}
          helper={text.closeToTrayHelper}
          bind:checked={() => settings.closeToTray, (value) => store.change('closeToTray', value)}
        />
      </SettingsRow>
      <SettingsRow>
        <Select
          row
          label={text.timezone}
          options={timezones}
          bind:value={() => settings.timezone, (value) => value && store.change('timezone', value)}
        />
      </SettingsRow>
      <SettingsRow label={text.weekStart}>
        <SegmentedControl
          label={text.weekStart}
          options={weekStarts}
          bind:value={
            () => (settings.weekStartsOn === 7 ? '7' : '1'),
            (value) => store.change('weekStartsOn', value === '7' ? 7 : 1)
          }
        />
      </SettingsRow>
    {:else if store.error}
      <ErrorState error={store.error} onretry={() => store.load()} />
    {:else}
      <div class="loading">
        <Skeleton />
        <Skeleton />
        <Skeleton width="60%" />
      </div>
    {/if}
  </Card>
</div>

<style>
  .page {
    display: grid;
    gap: var(--space-5);
    max-width: 720px;
  }

  .loading {
    display: grid;
    gap: var(--space-4);
  }
</style>
