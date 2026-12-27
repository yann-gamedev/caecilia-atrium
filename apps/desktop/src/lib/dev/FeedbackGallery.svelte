<script lang="ts">
  import Inbox from '@lucide/svelte/icons/inbox';

  import Button from '../components/ui/Button.svelte';
  import Card from '../components/ui/Card.svelte';
  import EmptyState from '../components/ui/EmptyState.svelte';
  import ErrorState from '../components/ui/ErrorState.svelte';
  import Skeleton from '../components/ui/Skeleton.svelte';
  import Toast from '../components/ui/Toast.svelte';
  import { toast } from '../stores/toast.svelte';
  import type { AppErrorDTO } from '../types/error';

  const locked: AppErrorDTO = {
    code: 'DB_LOCKED',
    message: 'Basis data sedang terkunci. Coba lagi.',
    requestId: 'dev',
    retryable: true,
  };
  const fatal: AppErrorDTO = {
    code: 'INTERNAL',
    message: 'Terjadi kesalahan pada aplikasi.',
    requestId: 'dev',
    retryable: false,
  };

  let count = $state(0);
  let retrying = $state(false);

  function retry() {
    retrying = true;
    setTimeout(() => (retrying = false), 1500);
  }
</script>

<Card title="EmptyState">
  <EmptyState
    icon={Inbox}
    title="Belum ada transaksi"
    description="Catat transaksi pertama untuk melihat ringkasan di sini."
  >
    {#snippet action()}<Button variant="primary">Catat Transaksi</Button>{/snippet}
  </EmptyState>
</Card>

<Card title="ErrorState">
  <ErrorState error={locked} onretry={retry} {retrying} />
  <ErrorState error={fatal} onretry={retry} />
</Card>

<Card title="Skeleton">
  <div class="stack">
    <Skeleton width="40%" height="28px" />
    <Skeleton />
    <Skeleton width="75%" />
    <Skeleton width="32px" height="32px" radius="full" />
  </div>
</Card>

<Card title="Toast">
  <div class="stack">
    <Toast tone="success" message="Transaksi disimpan." />
    <Toast tone="error" message="Transaksi tidak tersimpan. Coba lagi." />
    <div class="row">
      <Button onclick={() => toast.success(`Berhasil ${++count}`)}>Toast sukses</Button>
      <Button onclick={() => toast.error(`Bermasalah ${++count}`)}>Toast error</Button>
    </div>
  </div>
</Card>

<style>
  .stack {
    display: grid;
    gap: var(--space-3);
  }

  .row {
    display: flex;
    gap: var(--space-3);
  }
</style>
