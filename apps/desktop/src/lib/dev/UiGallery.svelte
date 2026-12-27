<!-- Galeri komponen, hanya dimuat di mode dev. Teksnya contoh, jadi tidak masuk i18n. -->
<script lang="ts">
  import Badge from '../components/ui/Badge.svelte';
  import Button from '../components/ui/Button.svelte';
  import Card from '../components/ui/Card.svelte';
  import FeedbackGallery from './FeedbackGallery.svelte';
  import FormGallery from './FormGallery.svelte';
  import ModalGallery from './ModalGallery.svelte';

  const themes = ['light', 'dark'] as const;
  const variants = ['primary', 'secondary', 'ghost', 'danger'] as const;
  const sizes = ['sm', 'md', 'lg'] as const;
  const tones = ['neutral', 'accent', 'positive', 'negative', 'warning'] as const;

  let clicks = $state(0);
</script>

<svelte:head><title>Galeri UI</title></svelte:head>

<main>
  {#each themes as theme (theme)}
    <div class="theme" data-theme={theme}>
      <h1>Tema {theme}</h1>

      <Card title="Button">
        {#each variants as variant (variant)}
          <div class="row">
            {#each sizes as size (size)}
              <Button {variant} {size} onclick={() => clicks++}>{variant} {size}</Button>
            {/each}
            <Button {variant} loading onclick={() => clicks++}>Menyimpan</Button>
            <Button {variant} disabled>Nonaktif</Button>
          </div>
        {/each}
        <p>Klik diterima: <output>{clicks}</output></p>
      </Card>

      <Card title="Badge">
        <div class="row">
          {#each tones as tone (tone)}<Badge {tone}>{tone}</Badge>{/each}
        </div>
      </Card>

      <Card title="Card dengan aksi" interactive>
        {#snippet action()}<Button variant="ghost" size="sm">Lihat semua</Button>{/snippet}
        Card interactive, arahkan kursor ke sini.
      </Card>

      <Card>Card tanpa header.</Card>

      <FormGallery />
      <FeedbackGallery />
      <ModalGallery />
    </div>
  {/each}
</main>

<style>
  main {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 520px), 1fr));
    min-height: 100vh;
  }

  .theme {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-6);
    background: var(--bg);
    color: var(--text);
  }

  h1 {
    margin: 0;
    font: var(--type-title);
  }

  p {
    margin: 0;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }
</style>
