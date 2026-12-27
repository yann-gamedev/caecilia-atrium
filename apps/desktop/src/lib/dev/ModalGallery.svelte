<script lang="ts">
  import Button from '../components/ui/Button.svelte';
  import Card from '../components/ui/Card.svelte';
  import Dialog from '../components/ui/Dialog.svelte';
  import Input from '../components/ui/Input.svelte';
  import SegmentedControl from '../components/ui/SegmentedControl.svelte';
  import Sheet from '../components/ui/Sheet.svelte';
  import Textarea from '../components/ui/Textarea.svelte';
  import { toast } from '../stores/toast.svelte';

  const kinds = [
    { value: 'expense', label: 'Pengeluaran' },
    { value: 'income', label: 'Pemasukan' },
  ] as const;

  let sheet = $state(false);
  let confirm = $state(false);
  let kind = $state<'expense' | 'income'>('expense');

  function remove() {
    confirm = false;
    sheet = false;
  }
</script>

<Card title="Sheet dan Dialog">
  <div class="row">
    <Button onclick={() => (sheet = true)}>Buka sheet</Button>
    <Button onclick={() => (confirm = true)}>Buka dialog</Button>
  </div>
</Card>

<Sheet open={sheet} title="Edit transaksi" onclose={() => (sheet = false)}>
  <div class="stack">
    <SegmentedControl label="Tipe" options={kinds} bind:value={kind} />
    <Input label="Keterangan" />
    <Input label="Tanggal" type="date" />
    <Textarea label="Catatan" />
  </div>
  {#snippet actions()}
    <Button variant="danger" onclick={() => (confirm = true)}>Hapus</Button>
    <Button variant="primary" onclick={() => toast.error('Transaksi tidak tersimpan.')}>
      Simpan
    </Button>
  {/snippet}
</Sheet>

<Dialog open={confirm} title="Hapus transaksi?" onclose={() => (confirm = false)}>
  Transaksi ini tidak bisa dikembalikan.
  {#snippet actions()}
    <Button onclick={() => (confirm = false)}>Batal</Button>
    <Button variant="danger" onclick={remove}>Hapus</Button>
  {/snippet}
</Dialog>

<style>
  .row {
    display: flex;
    gap: var(--space-3);
  }

  .stack {
    display: grid;
    gap: var(--space-4);
  }
</style>
