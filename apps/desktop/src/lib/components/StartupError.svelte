<script lang="ts">
  import { id } from '../i18n/id';

  let {
    status,
    retrying,
    onretry,
  }: { status: 'locked' | 'error'; retrying: boolean; onretry: () => void } = $props();

  const text = id.startupError;
</script>

<main class="startup-error" aria-labelledby="startup-error-title">
  <div role="alert">
    <h1 id="startup-error-title">{text.title}</h1>
    <p>{text[status]}</p>
  </div>
  <p>
    {text.logLabel}: <code>{text.logPath}</code>
  </p>
  <button type="button" onclick={onretry} disabled={retrying} aria-busy={retrying}>
    {retrying ? text.retrying : text.retry}
  </button>
</main>

<style>
  .startup-error {
    max-width: 40rem;
    margin: 0 auto;
    padding: 3rem 1.5rem;
  }

  code {
    overflow-wrap: anywhere;
  }
</style>
