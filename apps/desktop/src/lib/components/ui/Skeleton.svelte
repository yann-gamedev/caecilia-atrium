<!-- Tandai kontainernya dengan `aria-busy` selama memuat; blok ini hanya visual. -->
<script lang="ts">
  type Props = {
    /** Panjang CSS, misalnya `60%` atau `120px`. */
    width?: string;
    height?: string;
    radius?: 'sm' | 'md' | 'lg' | 'full';
  };

  let { width = '100%', height = '16px', radius = 'sm' }: Props = $props();
</script>

<div
  class="skeleton"
  aria-hidden="true"
  style:width
  style:height
  style:border-radius="var(--radius-{radius})"
></div>

<style>
  .skeleton {
    max-width: 100%;
    background: var(--surface-sunken);
    animation: shimmer 1.6s ease-in-out infinite alternate;
  }

  /* Kilau lewat opacity, karena ADR-011 melarang latar bergradasi. */
  @keyframes shimmer {
    to {
      opacity: 0.5;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .skeleton {
      animation: none;
    }
  }
</style>
