<script lang="ts">
  import MailIcon from '@lucide/svelte/icons/mail';
  import { readyApplets } from '../../applets';
  import { FOOTER } from '../content';

  const applets = readyApplets();
  // Read when the page loads, so the notice never goes stale between releases.
  const year = new Date().getFullYear();

  const LINK =
    'rounded-sm body-6 text-muted-foreground transition-colors duration-300 ease-weighted outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background';
</script>

{#snippet heading(text: string, id: string)}
  <h2 {id} class="m-0 caption-3 tracking-wider text-muted-foreground uppercase">{text}</h2>
{/snippet}

<footer class="mt-8 border-t bg-card">
  <div
    class="mx-auto grid w-full max-w-5xl gap-12 px-6 py-16 sm:grid-cols-2 md:grid-cols-[2fr_1fr_1fr]"
  >
    <div class="flex flex-col gap-4 sm:col-span-2 md:col-span-1">
      <a
        href="/"
        class="flex w-fit items-center gap-2 rounded-md title-1 outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background"
      >
        <!-- The sidebar's mark, at a size that holds its own here. -->
        <span
          aria-hidden="true"
          class="flex size-8 items-center justify-center rounded-lg bg-primary body-1 text-primary-foreground"
          >S</span
        >
        {FOOTER.owner}
      </a>
      <p class="m-0 max-w-xs body-6 text-pretty text-muted-foreground">
        {FOOTER.summary}
        {FOOTER.privacy}
      </p>
    </div>

    <nav aria-labelledby="footer-make" class="flex flex-col gap-4">
      {@render heading(FOOTER.makeHeading, 'footer-make')}
      <ul class="m-0 flex list-none flex-col gap-3 p-0">
        {#each applets as applet (applet.id)}
          <li><a href={applet.path} class={LINK}>{applet.name}</a></li>
        {/each}
      </ul>
    </nav>

    <section aria-labelledby="footer-support" class="flex flex-col gap-4">
      {@render heading(FOOTER.supportHeading, 'footer-support')}
      <div class="flex flex-col gap-1">
        <a
          href="mailto:{FOOTER.supportEmail}"
          class={[LINK, 'flex w-fit items-center gap-2 break-all']}
        >
          <MailIcon aria-hidden="true" class="size-4 shrink-0" />
          {FOOTER.supportEmail}
        </a>
        <p class="m-0 caption-5 text-muted-foreground">{FOOTER.supportNote}</p>
      </div>
    </section>
  </div>

  <div class="border-t">
    <div
      class="mx-auto flex w-full max-w-5xl flex-col items-center gap-2 px-6 py-6 text-center sm:flex-row sm:justify-between sm:text-left"
    >
      <p class="m-0 caption-2 text-muted-foreground">
        © {year}
        {FOOTER.owner}. {FOOTER.rights}
      </p>
      <p class="m-0 flex items-center gap-2 caption-2 text-muted-foreground">
        <span aria-hidden="true" class="size-2 rounded-full bg-primary"></span>
        {FOOTER.status}
      </p>
    </div>
  </div>
</footer>
