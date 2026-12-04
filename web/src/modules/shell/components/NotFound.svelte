<script lang="ts">
  import { readyApplets } from '../../applets';
  import { getAppRouter } from '../../router';

  const router = getAppRouter();
  const places = [
    { name: 'Home', href: '/' },
    ...readyApplets().map((applet) => ({ name: applet.name, href: applet.path })),
  ];
</script>

<div class="mx-auto grid w-full max-w-2xl content-start gap-4 px-6 pt-10 pb-12">
  <p class="m-0">
    There’s no page at <code class="rounded-sm bg-muted px-1.5 py-0.5">{router.pathname}</code>.
  </p>
  <nav aria-label="Places to go">
    <ul class="m-0 grid list-none gap-2 p-0">
      {#each places as place (place.href)}
        <li>
          <a
            href={place.href}
            class="rounded-sm text-secondary underline-offset-4 outline-hidden hover:underline focus-visible:ring-2 focus-visible:ring-ring"
            >{place.name}</a
          >
        </li>
      {/each}
    </ul>
  </nav>
</div>
