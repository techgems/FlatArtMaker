# Acrylic flat to paint: Applet specification (exploratory)

Everything in the [master spec](../SPEC.md) applies. **Pipeline**, its numbered steps, **SVG import** and the controls refer to the [flat-art spec](flat-art.md).

**History:** this started as **outline mode** in the flat-art spec. On 2026-11-24 it became the **outline art** applet, and the same day the user renamed and redefined it as this one. Outline art's regions, colour suggestions and grouping are gone. On 2026-11-25 the user limited the inputs to black-and-white art. On 2026-12-07 the user lifted that limit for SVGs: an SVG of any colours is accepted, and its colours are read as base or art, while the **output** stays black and white.

**When:** after flat-art v1 (its milestones 0–5).

## Goal
Turn line art into a model that the user **paints by hand with acrylic markers** after printing:
- a **base**, always **white**: the surface that gets painted
- the **art** (the lines), always **black**, raised on top of the base

The raised black lines wall off each area, so the marker paint stays inside them.

**There is no colour output of any kind other than black and white.** Exactly two output colours, fixed, whatever the input looks like. The tool never adds, mixes, suggests or exports a third colour, and it has:
- no output colour count, no colour-mapping editor, no painting, no edit log
- no paint guide and no marking of the areas to paint

**All colouring happens on the printed object.**

**Reading the input's colours is not colour output.** An input may hold more than two colours. Each one is read as either base or art (see **From an SVG** and **From an image**), and that only decides which of the two fixed output colours a shape ends up in. Set by the user, 2026-12-07.

## Inputs
Exactly one of:
- **A black-and-white image** (PNG, JPG or WebP). The tool traces it into an SVG (see **From an image**).
- **An SVG the user made beforehand**, for example with Inkscape's "Trace Bitmap". It is used as it is; no SVG is generated (see **From an SVG**).

**An SVG may hold any number of colours.** It is never refused for its colours: every colour is read as base or art (see **From an SVG**, **Colours**). Art that isn't already black and white is accepted with a warning, so the user knows the output drops to two colours.

**An image should be black and white.** A colour image isn't refused either, but the tool only splits it by brightness (see **From an image**), which rarely gives a usable result.

The UI says what art the applet takes before upload, as flat art says what art it takes.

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
- **Colours:** every fill is read as **art** (printed black) or **base** (printed white). No fill colour is refused.
  - **Grouping:** fills that look the same are one colour, by flat art's rule for detected colours (near black, then 2.5 ΔE chains). A vectoriser that left one real colour as a dozen near-identical fills gives one colour here.
  - **The suggestion:** a colour whose **HSL lightness** is below **0.50** is suggested as **art**; **0.50** or above as **base**. It is only a suggestion, and it is wrong often enough to be worth overruling: a fully saturated red, blue or yellow sits at exactly 0.50 and so is suggested as base.
  - **Two colours or fewer: nothing is asked.** With two, the **darker** is art and the lighter is base, whatever the suggestion says, so light grey on white still gives lines on a base. With one, the suggestion decides.
  - **More than two colours: the user decides,** in a **pre-screen** before any model is built.
  - **At least one colour must be art.** A choice that leaves nothing as art is refused, with a message saying why. Every colour as art is allowed.
  - **When the engine can't decide** — two colours of equal lightness, or a single colour the suggestion calls base, which would leave no art — the pre-screen opens as it does for three colours.
  - **Everything else the SVG may hold** is as flat art's **SVG import** says: gradients, patterns, embedded images, text, masks, filters and partial opacity are still refused, naming what's wrong.
  - Set by the user, 2026-12-07. Before that, only `#000000` and `#ffffff` were accepted and any other fill was refused.
- **No threshold:** the colours already say which faces are art.

### Pre-screen (an SVG with more than two colours)
Shown once, after upload, before any model is built:
- A warning that the art holds more colours than the output has, that nothing is rejected, and that each colour needs a role.
- One row per colour, largest area first: the colour, its share of the art, and a **base / art** choice, preset to the suggestion and marked as the suggestion. A role is never shown by colour alone.
- The picture, redrawn in black and white as the choices change, so the user sees the lines they'll get.
- **Continue** builds the model. It is disabled while no colour is art, with the reason shown.

The roles are an ordinary setting: saved with the project, and changed later by reopening the pre-screen from the model page. A black-and-white SVG never shows it.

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
- **From an SVG:** the pixel and tracing settings are hidden, as in flat-art's **SVG import**. The art is used **as drawn**: it is never thickened, and **nothing checks its line widths**. There is no minimum line width control for an SVG and no thin-line warning.
  - **Why:** the check sounded useful in theory and has never been needed in practice — not here, and not in flat art, where the thin-feature fix was dropped unused (2026-11-28). It can come back if a real print calls for it. Set by the user, 2026-12-08; this replaces the warning set on 2026-11-25.
- **Colour roles:** which of the SVG's colours are art and which are base (see **Pre-screen**). Shown only when the SVG holds more than two colours; the model page links back to it.
- **Not shown:** everything about **output** colours: an output colour count, the base colour and the colour editor. The output is always the two fixed colours.

## Preview tabs
- **From an image:** **Original**, **Vector (SVG)** (the traced art, which is also the SVG download) and **3D**, opening on **Vector (SVG)**. There is no **Mapped colours** tab.
- **From an SVG:** only **Original** and **3D**, opening on **3D**, the same rule flat art follows for an SVG. An SVG that needs the **pre-screen** shows it first; the tabs open once the user continues.

## Saved projects
As flat art: the original file, the settings (with the threshold and the thickening settings, and an SVG project's colour roles) and `schemaVersion`. There is no edit log. A saved project opens on its model, never back at the pre-screen.

## Expected strengths
- **Robust tracing:** only two levels, so there are no slivers from in-between edge colours.
- **One filament change:** white for the base, black from height B up.
- **Hides small flaws:** the paint covers the base, and the raised lines hide paint that runs to their edge.

## Known limits
- **Paint only stays in areas a line closes.** A gap in a line lets two areas run together.
- **One threshold sets line width and closure.** Too high breaks thin lines, so gaps open; too low thickens lines, so small areas close up or vanish.
- **Thickening eats into the areas to paint.** At small print sizes, small areas can close up.
- **Nothing checks line width on an SVG.** A line too thin to print, or too thin to hold the paint back, prints as it is. The user judges that in their own editor.
- **Two colours is a lossy reading.** Art with real colour in it loses that colour: every shape becomes either a raised line or a space to paint. That's the point of the applet, but it means a colour illustration rarely makes a good input.

## Open questions
- None at present.
