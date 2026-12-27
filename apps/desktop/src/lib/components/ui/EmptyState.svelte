<script lang="ts">
  import type { LucideIcon } from '@lucide/svelte';
  import type { Snippet } from 'svelte';

  type Props = {
    icon: LucideIcon;
    title: string;
    /** Satu kalimat. */
    description: string;
    /** Satu tombol atau link. */
    action?: Snippet;
  };

  let { icon: Icon, title, description, action }: Props = $props();
</script>

<div class="empty">
  <Icon size={32} aria-hidden="true" />
  <p class="title">{title}</p>
  <p class="description">{description}</p>
  {#if action}<div class="action">{@render action()}</div>{/if}
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: var(--space-8) var(--space-6);
    color: var(--text-secondary);
    text-align: center;
  }

  p {
    max-width: 40ch;
    margin: 0;
  }

  .title {
    margin-top: var(--space-3);
    color: var(--text);
    font: var(--type-headline);
  }

  .description {
    margin-top: var(--space-1);
  }

  .action {
    margin-top: var(--space-4);
  }
</style>
