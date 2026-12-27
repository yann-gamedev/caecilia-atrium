<script lang="ts">
  import Card from '../components/ui/Card.svelte';
  import Checkbox from '../components/ui/Checkbox.svelte';
  import Input from '../components/ui/Input.svelte';
  import SegmentedControl from '../components/ui/SegmentedControl.svelte';
  import Select from '../components/ui/Select.svelte';
  import Textarea from '../components/ui/Textarea.svelte';
  import Toggle from '../components/ui/Toggle.svelte';

  const types = [
    { value: 'expense', label: 'Pengeluaran' },
    { value: 'income', label: 'Pemasukan' },
    { value: 'transfer', label: 'Transfer' },
  ] as const;

  let type = $state<(typeof types)[number]['value']>('expense');
  let name = $state('');
  let note = $state('');
  let category = $state<(typeof types)[number]['value'] | ''>('');
  let autostart = $state(false);
  let agreed = $state(false);
</script>

<Card title="Form">
  <div class="grid">
    <SegmentedControl label="Tipe" options={types} bind:value={type} />
    <Input label="Nama" placeholder="Makan siang" helper="Maksimal 80 huruf" bind:value={name} />
    <Select label="Kategori" options={types} placeholder="Pilih kategori" bind:value={category} />
    <Textarea label="Catatan" placeholder="Opsional" bind:value={note} />
    <Toggle label="Jalankan saat login" helper="Dibuka di tray" bind:checked={autostart} />
    <Checkbox label="Tandai selesai" bind:checked={agreed} />
    <output>{JSON.stringify({ type, name, category, note, autostart, agreed })}</output>
  </div>
</Card>

<Card title="Form: error dan nonaktif">
  <div class="grid">
    <SegmentedControl label="Tipe error" options={types} error="Pilih tipe transaksi." />
    <Input label="Nama error" value="" error="Nama wajib diisi." />
    <Select
      label="Kategori error"
      options={types}
      error="Pilih satu kategori."
      placeholder="Pilih"
    />
    <Checkbox label="Setuju" error="Centang untuk melanjutkan." />
    <SegmentedControl label="Tipe nonaktif" options={types} value="income" disabled />
    <Input label="Nama nonaktif" value="Kopi" disabled />
    <Toggle label="Toggle nonaktif" checked disabled />
    <Checkbox label="Checkbox nonaktif" checked disabled />
  </div>
</Card>

<style>
  .grid {
    display: grid;
    gap: var(--space-4);
  }

  output {
    color: var(--text-secondary);
    font: var(--type-caption);
    overflow-wrap: anywhere;
  }
</style>
