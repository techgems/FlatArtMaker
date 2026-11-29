# Acrylic flat to paint: Applet specification (exploratory)

Everything in the [master spec](../SPEC.md) applies. **Pipeline**, its numbered steps, **SVG import** and the controls refer to the [flat-art spec](flat-art.md).

**History:** this started as **outline mode** in the flat-art spec. On 2026-11-24 it became the **outline art** applet, and the same day the user renamed and redefined it as this one. Outline art's regions, colour suggestions and grouping are gone. On 2026-11-25 the user limited the inputs to black-and-white art.

**When:** after flat-art v1 (its milestones 0–5).

## Goal
Turn black-and-white line art into a model that the user **paints by hand with acrylic markers** after printing:
- a **base**, always **white**: the surface that gets painted
- the **art** (the lines), always **black**, raised on top of the base

The raised black lines wall off each area, so the marker paint stays inside them.

**All colouring happens on the printed object.** The two colours are fixed, and the tool does no colour work of any kind:
- no colour detection, output colour count, colour-mapping editor, painting or edit log
- no paint guide or marking of the areas to paint

## Inputs
Exactly one of:
- **A black-and-white image** (PNG, JPG or WebP). The tool traces it into an SVG (see **From an image**).
- **An SVG the user made beforehand**, for example with Inkscape's "Trace Bitmap". It is used as it is; no SVG is generated (see **From an SVG**).

Colour images and colour SVGs are not inputs. The UI says this before upload, as flat art says what art it takes.

## From an image
- **Outside:** a transparent background marks "outside the piece", as in Pipeline step 1.
- **Black and white:** a brightness **threshold** splits the pixels. Darker than the threshold is **art**; everything else that isn't outside is **base**. A black-and-white image still has grey pixels (anti-aliased edges, scans), and the threshold decides where they go.
- **Tracing:** the two-label map goes through Pipeline steps 6 and 7 (printability, then tracing), so the lines get the same curves and shared borders as in flat art. Printability here is **Thicken thin lines** (see **Controls**), not flat-art's thin-feature fix.

**Threshold control:**
- **Name and meaning:** labelled **"Threshold"**, the term Inkscape and vtracer both use. It works like Inkscape's "Trace Bitmap" **brightness cutoff**.
- **Scale:** 0.000–1.000, step 0.001, three decimals, with a number box for exact entry. That gives 1001 steps, where vtracer's 0–255 scale gives 256; the finer scale is why Inkscape's is the model here.
- **Default:** 0.450, Inkscape's default.
- **Brightness formula:** match Inkscape's. Confirm its exact formula before implementing.
- **An ordinary setting:** changing it re-runs the stages after it.

## From an SVG
- **No SVG generation:** the file is read and flattened as in flat-art's **SVG import**, steps 1 and 2, and never traced. Only what's visible counts, the same content is supported and refused, and the curves are kept.
- **Colours:**
  - **Black** fills (`#000000`, including the default fill) are art.
  - **White** fills (`#ffffff`) are base.
  - **Any other fill colour is refused,** with a message naming the colour.
- **No threshold:** the colours already say which faces are art.

## Output model
- **Base:** white, from z=0 to z=B.
  - **Always present.** B can't be 0 here: the base is what gets painted.
  - **Outline:** the outer edge of everything that isn't outside.
  - **Holes:** filled by default, as flat art's "Fill holes in base". The areas inside the lines often count as outside, as in a black-only SVG or a PNG with transparent fills. Filling the holes puts the base under them.
- **Art:** black, from z=B to z=B+C: the art faces raised as straight extrusions.
- **The areas to paint have no geometry of their own.** They are the base's top face between the lines.
- **Geometry limits:** the same as flat art: solids only, straight extrusions only.

## Outputs
- **3MF**, in both of flat art's slicer formats (**PrusaSlicer**, and **Bambu Studio / Orca**):
  - two parts: `Base` (white) on extruder 1, and `Art` (black) on extruder 2
  - built by Pipeline steps 8 and 9 and the `SlicerDialect` adapters, with a fixed two-colour palette
- **STEP:** a `Base` component and an `Art` component, with the same grouped-bodies structure as flat art.
- **SVG:** only for an image project: the traced art, black on white. An SVG project offers no SVG download, because it would only repeat the uploaded file.

## Controls
- **Kept from flat art:** colour layer height C (here, the height of the art), base height B (never 0 here), the X/Y size, and "Fill holes in base".
- **Threshold:** for an image only.
- **Thicken thin lines:** replaces flat-art's "Fix thin features". For an image only, because it works on pixels.
  - **When on:** any part of the art narrower than the minimum line width, in any X/Y direction, is widened to that width. The extra width comes out of the base around it, the piece's outline never changes, and wide lines are left as they are.
  - **When off:** the art is kept as traced.
  - **Default:** on.
  - **Minimum line width:** 0.25–1.2 mm, step 0.05, default 0.25 mm. As with `MinFeatureWidth` in flat art, the domain type can't hold less than 0.25 mm.
  - **The exact method** (which morphological operations) is settled by the task that implements it, with tests.
- **From an SVG:** the pixel and tracing settings are hidden, as in flat-art's **SVG import**. The art is never thickened. Instead, a warning says the art has lines thinner than the minimum line width and shows where they are. For an SVG, the minimum line width is still shown (default 0.25 mm), because it sets this check. The user fixes the lines in their own editor and uploads the SVG again. How thin lines are measured on vector shapes is settled by the task that implements it. Set by the user, 2026-11-25.
- **Not shown:** everything about colours: the colour count, detected colours, the base colour and the colour editor.

## Preview tabs
- **From an image:** **Original**, **Vector (SVG)** (the traced art, which is also the SVG download) and **3D**, opening on **Vector (SVG)**. There is no **Mapped colours** tab.
- **From an SVG:** only **Original** and **3D**, opening on **3D**, the same rule flat art follows for an SVG.

## Saved projects
As flat art: the original file, the settings (with the threshold and the thickening settings) and `schemaVersion`. There is no edit log.

## Expected strengths
- **Robust tracing:** only two levels, so there are no slivers from in-between edge colours.
- **One filament change:** white for the base, black from height B up.
- **Hides small flaws:** the paint covers the base, and the raised lines hide paint that runs to their edge.

## Known limits
- **Paint only stays in areas a line closes.** A gap in a line lets two areas run together.
- **One threshold sets line width and closure.** Too high breaks thin lines, so gaps open; too low thickens lines, so small areas close up or vanish.
- **Thickening eats into the areas to paint.** At small print sizes, small areas can close up.

## Open questions
- None at present.
