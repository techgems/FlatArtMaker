<script lang="ts">
  // Shown before upload, as the SPEC asks: what kind of art the app reads.
  import InfoIcon from '@lucide/svelte/icons/info';
  import * as Alert from '$shared/ui/alert/index.js';
</script>

<Alert.Root role="note" class="border-l-4 border-l-secondary">
  <InfoIcon aria-hidden="true" />
  <div class="grid gap-1.5 leading-relaxed">
    <p class="m-0">
      <strong>Upload a colour SVG of flat art.</strong>
      Solid fills only, with text converted to paths; only what shows is printed. Nothing is uploaded:
      it all runs in your browser.
    </p>
    <p class="m-0">Have an image instead? Vectorise it first, for example in:</p>
    <ul class="m-0 list-disc pl-5">
      <li><strong>Affinity</strong> (free): <strong>Vector → Image Trace</strong></li>
      <li><strong>Inkscape:</strong> <strong>Path → Trace Bitmap</strong></li>
    </ul>
  </div>
</Alert.Root>
