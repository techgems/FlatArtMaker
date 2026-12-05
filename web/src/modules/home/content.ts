// The home page's words and pictures, as approved by the user on 2026-12-04
// (task 30, "Approved content"). Every claim traces to SPEC.md or
// specs/flat-art.md; change copy here, not in the components.
import type { Component } from 'svelte';
import DownloadIcon from '@lucide/svelte/icons/download';
import LayersIcon from '@lucide/svelte/icons/layers';
import LockIcon from '@lucide/svelte/icons/lock';
import PaletteIcon from '@lucide/svelte/icons/palette';
import PencilRulerIcon from '@lucide/svelte/icons/pencil-ruler';
import RulerIcon from '@lucide/svelte/icons/ruler';
import SlidersHorizontalIcon from '@lucide/svelte/icons/sliders-horizontal';
import UploadIcon from '@lucide/svelte/icons/upload';

export interface Picture {
  /** The largest version; also the fallback for browsers without `srcset`. */
  readonly src: string;
  /** Every version, so a phone fetches the small one. */
  readonly srcset: string;
  readonly alt: string;
  readonly width: number;
  readonly height: number;
}

export interface Point {
  readonly title: string;
  readonly text: string;
  readonly icon: Component;
}

export interface Question {
  readonly question: string;
  readonly answer: string;
}

/**
 * The pictures. Dragonite stands in until the user supplies original art
 * (task 30, "Later step"): swapping it changes these files, this text and
 * the hero's preload in index.html only.
 */
export const PICTURES = {
  model: {
    src: '/home/dragonite-model.webp',
    srcset: '/home/dragonite-model-640.webp 640w, /home/dragonite-model.webp 992w',
    alt: 'A round coaster of Dragonite flying beside a yellow plane, shown as a 3D model in flat art: each colour is a raised part on a black base.',
    width: 992,
    height: 788,
  },
  svg: {
    src: '/home/dragonite-svg.webp',
    srcset: '/home/dragonite-svg-540.webp 540w, /home/dragonite-svg.webp 720w',
    alt: 'The flat colour SVG it was made from: Dragonite and a yellow plane inside a blue ring.',
    width: 720,
    height: 720,
  },
} as const satisfies Record<string, Picture>;

export const HERO = {
  /** Two lines; the break falls between the thought's two halves. */
  headline: ['Turn flat colour art into', 'STEP files you can edit'],
  subheadline:
    'Upload a colour SVG and get a STEP with real curves for Fusion or Onshape, plus a colour separated 3MF for PrusaSlicer or Bambu Studio.',
} as const;

export const PRIMARY_ACTION = {
  label: 'Open flat art',
  /** The flat art applet's id in the registry. */
  appletId: 'flat-art',
  proof: ['Free open beta', 'No account', 'Nothing leaves your browser'],
} as const;

export const BENEFITS: readonly Point[] = [
  {
    title: 'Edit it in CAD',
    text: 'The STEP has real curves, not a mesh, so you can resize, cut or extrude it in Fusion or Onshape.',
    icon: PencilRulerIcon,
  },
  {
    title: 'One part per colour',
    text: 'The 3MF opens with each colour as its own body on its own extruder, numbered 1, 2, 3 with no gaps. Pick PrusaSlicer, or Bambu Studio and Orca, when you download.',
    icon: LayersIcon,
  },
  {
    title: 'Every colour counts',
    text: 'Each colour in your SVG starts as its own filament, with no limit. Lower the colour count to merge the closest ones, or remap them in the colour editor.',
    icon: PaletteIcon,
  },
  {
    title: 'Your size, your layers',
    text: 'Set the print size in millimetres and the base and colour layer heights. The proportions follow your art.',
    icon: RulerIcon,
  },
  {
    title: 'Private by default',
    text: 'Everything runs in your browser. Nothing is uploaded, and projects save on your device as you work.',
    icon: LockIcon,
  },
];

/** Two or more lines; the break falls after the first sentence. */
export const TAGLINE = ['Flat art goes in.', 'A model you can keep editing comes out.'] as const;

export const STEPS: readonly Point[] = [
  {
    title: 'Upload a colour SVG',
    text: 'Export it from Affinity, Illustrator or Inkscape. Have a PNG? Trace it in Affinity or Inkscape first.',
    icon: UploadIcon,
  },
  {
    title: 'Set colours and size',
    text: 'Choose how many colours to keep, the print size and the layer heights, and check the 3D preview.',
    icon: SlidersHorizontalIcon,
  },
  {
    title: 'Download',
    text: 'STEP for CAD, 3MF for your slicer, or the generated colour SVG.',
    icon: DownloadIcon,
  },
];

export const PROOF = {
  before: 'Before: the colour SVG',
  /** Counted from flat art's output for this SVG on 2026-12-04. */
  after: 'After: 13 colours, each its own part on its own extruder',
} as const;

export const QUESTIONS: readonly Question[] = [
  {
    question: 'Is StepStudio free?',
    answer: "Yes. It's in open beta, and every feature is free to use with no limits.",
  },
  {
    question: 'Do I need an account?',
    answer:
      "No. There's no server: your files never leave your browser, and projects save on this device.",
  },
  {
    question: 'Where are my projects saved?',
    answer:
      "In your browser's storage, automatically, as you work. Clearing this site's data deletes them.",
  },
  {
    question: 'What art works best?',
    answer:
      "Flat, vector style art in solid colours, like logos, badges and stickers. Photos and gradients aren't supported.",
  },
  {
    question: 'I only have a PNG or JPG. What now?',
    answer:
      'Trace it into an SVG first: in Affinity (free), use Vector → Image Trace; in Inkscape, use Path → Trace Bitmap.',
  },
  {
    question: 'Which CAD apps open the STEP?',
    answer: "It's built to open cleanly in Fusion, and should open in Onshape too.",
  },
  {
    question: 'Which slicers does the 3MF work with?',
    answer:
      'PrusaSlicer, and Bambu Studio and Orca slicers. You pick the format when you download.',
  },
  {
    question: 'How many colours can my art have?',
    answer:
      'As many as it shows. Each colour becomes one filament slot, and you can lower the count to merge similar colours.',
  },
  {
    question: 'Why was my SVG refused?',
    answer:
      "Text, gradients, patterns, embedded images, masks, filters and partial transparency aren't supported, and the message says which one it found. Convert text to paths before exporting.",
  },
  {
    question: 'How big can I print?',
    answer: "The longest side can be 20 to 300 mm. The other side follows your art's proportions.",
  },
];
