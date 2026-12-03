<script lang="ts">
  // Shown before upload, as the SPEC asks: what kind of art the app reads.
</script>

<div class="notice" role="note">
  <p>
    <strong>Upload a colour SVG of flat art.</strong>
    Solid fills only, with text converted to paths; only what shows is printed. Nothing is uploaded: it
    all runs in your browser.
  </p>
  <p>Have an image instead? Vectorise it first, for example in:</p>
  <ul>
    <li><strong>Affinity</strong> (free): <strong>Vector → Image Trace</strong></li>
    <li><strong>Inkscape:</strong> <strong>Path → Trace Bitmap</strong></li>
  </ul>
</div>

<style>
  .notice {
    display: grid;
    gap: 0.4rem;
    padding: 0.75rem 1rem;
    line-height: 1.45;
    background: var(--color-surface);
    border-left: 4px solid var(--color-accent);
    border-radius: var(--radius);
  }

  p,
  ul {
    margin: 0;
  }

  ul {
    padding-left: 1.25rem;
  }
</style>
