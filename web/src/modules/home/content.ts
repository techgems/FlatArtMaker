// The home page's words and pictures, as approved by the user on 2026-12-15
// (task 48, "Approved content"). Every claim traces to SPEC.md,
// specs/flat-art.md or specs/acrylic-flat-to-paint.md; change copy here, not
// in the components. Applet names and paths come from the registry.
import type { Component } from 'svelte';
import DownloadIcon from '@lucide/svelte/icons/download';
import LayersIcon from '@lucide/svelte/icons/layers';
import LockIcon from '@lucide/svelte/icons/lock';
import MousePointerClickIcon from '@lucide/svelte/icons/mouse-pointer-click';
import PencilRulerIcon from '@lucide/svelte/icons/pencil-ruler';
import RulerIcon from '@lucide/svelte/icons/ruler';
import UploadIcon from '@lucide/svelte/icons/upload';
import type { AppletId } from '../applets';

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

/** One "What can you make?" card: an outcome, and the applet that makes it. */
export interface MakeCard {
  readonly appletId: AppletId;
  readonly title: string;
  /** The applet's downloads, shown after its name in the card's tag. */
  readonly outputs: string;
  /** A short badge beside the tag, such as "New". */
  readonly badge?: string;
  readonly description: string;
  /** Facts counted from the applet's real output, or stated in its spec. */
  readonly chips: readonly string[];
  /** The SVG the example started from. */
  readonly before: Picture;
  /** The 3D model the applet made from it. */
  readonly after: Picture;
}

/**
 * The hero's picture. Dragonite stands in until the user supplies original
 * art (task 30, "Later step"); task 49 decides what the hero shows.
 */
export const HERO_PICTURE: Picture = {
  src: '/home/dragonite-model.webp',
  srcset: '/home/dragonite-model-640.webp 640w, /home/dragonite-model.webp 992w',
  alt: 'A round coaster of Dragonite flying beside a yellow plane, shown as a 3D model in flat art: each colour is a raised part on a black base.',
  width: 992,
  height: 788,
};

export const HERO = {
  /** Two lines, each under the 680px column at Heading 1; the break falls
      before the clause that says what the models are for. */
  headline: ['Turn SVG art into models', 'you can edit and print'],
  subheadline:
    'Get a STEP with real curves for Fusion or Onshape, plus a 3MF ready for PrusaSlicer or Bambu Studio. Print it in full colour, or in black and white to paint by hand.',
} as const;

/** The "What can you make?" section's id: the primary action scrolls to it. */
export const MAKE_SECTION_ID = 'make';

export const PRIMARY_ACTION = {
  label: 'Choose what to make',
  proof: ['Free open beta', 'No account', 'Nothing leaves your browser'],
} as const;

export const MAKE = {
  heading: 'What can you make?',
  sentence:
    'Multicolour coasters, signs and badges, or plaques you colour in by hand. Pick one and open the applet that makes it.',
  /** Labels on each card's two pictures. */
  beforeLabel: 'Your SVG',
  afterLabel: '3D render',
  /** The card's button reads "Make one in <applet name>". */
  action: 'Make one in',
} as const;

/**
 * One card per outcome. Each ready applet needs at least one; adding an
 * applet means adding its cards here, with no component changes.
 */
export const MAKE_CARDS: readonly MakeCard[] = [
  {
    appletId: 'flat-art',
    title: 'Multicolour coasters, signs, badges and wall art',
    outputs: 'STEP, 3MF, SVG',
    description:
      'Every colour in your SVG becomes its own part on its own extruder, ready for an AMS or MMU. Resize or cut the STEP in CAD first if you like.',
    // Counted from flat art's output for this SVG on 2026-12-04 (task 30).
    chips: ['13 colours', '13 parts'],
    before: {
      src: '/home/dragonite-svg-540.webp',
      srcset: '/home/dragonite-svg-300.webp 300w, /home/dragonite-svg-540.webp 540w',
      alt: 'The flat colour SVG it was made from: Dragonite and a yellow plane inside a blue ring.',
      width: 540,
      height: 540,
    },
    after: HERO_PICTURE,
  },
  {
    appletId: 'acrylic-flat-to-paint',
    title: 'Plaques to paint with acrylic markers',
    outputs: 'STEP, 3MF',
    badge: 'New',
    description:
      'Raised black lines on a white base wall off every area, so the paint stays inside the lines. Any colours go in; it always prints in two.',
    // Acrylic's spec: "Outputs" (two parts) and "Expected strengths".
    chips: ['2 parts: base and lines', 'One filament change'],
    before: {
      src: '/home/zelda-svg.webp',
      srcset: '/home/zelda-svg-300.webp 300w, /home/zelda-svg.webp 450w',
      alt: 'The full colour stained glass SVG it was made from: Zelda under a red arch, with blue and yellow panes.',
      width: 450,
      height: 616,
    },
    after: {
      src: '/home/zelda-model.webp',
      srcset: '/home/zelda-model-640.webp 640w, /home/zelda-model.webp 992w',
      alt: 'The same stained glass Zelda as a 3D model in acrylic flat to paint: raised black lines on a white base, ready to paint.',
      width: 992,
      height: 788,
    },
  },
];

export const BENEFITS: readonly Point[] = [
  {
    title: 'Edit it in CAD',
    text: "The STEP keeps your art's curves, so you can resize, cut or extrude it in Fusion or Onshape.",
    icon: PencilRulerIcon,
  },
  {
    title: 'Ready for your slicer',
    text: 'The 3MF opens with each colour as its own part on its own extruder. Pick PrusaSlicer, or Bambu Studio and Orca, when you download.',
    icon: LayersIcon,
  },
  {
    title: 'Your size, your layers',
    text: 'Set the print size in millimetres and the base and layer heights. The proportions follow your art.',
    icon: RulerIcon,
  },
  {
    title: 'Private by default',
    text: 'Everything runs in your browser. Nothing is uploaded, and projects save on your device as you work.',
    icon: LockIcon,
  },
];

/** Two or more lines; the break falls after the first sentence. */
export const TAGLINE = ['Your art goes in.', 'A model you can keep editing comes out.'] as const;

export const STEPS: readonly Point[] = [
  {
    title: 'Pick what to make',
    text: 'Full colour parts, or black lines to paint. Each applet says what art it takes before you upload.',
    icon: MousePointerClickIcon,
  },
  {
    title: 'Upload your SVG',
    text: 'Export it from Affinity, Illustrator or Inkscape, then set the print size and layer heights and check the 3D preview.',
    icon: UploadIcon,
  },
  {
    title: 'Download',
    text: 'STEP for CAD and 3MF for your slicer. Flat art also gives you its colour SVG.',
    icon: DownloadIcon,
  },
];

export const QUESTIONS: readonly Question[] = [
  {
    question: 'Is StepStudio free?',
    answer: "Yes. It's in open beta, and every applet is free to use with no limits.",
  },
  {
    question: 'Do I need an account?',
    answer:
      "No. There's no server: your files never leave your browser, and projects save on this device.",
  },
  {
    question: 'Where are my projects saved?',
    answer:
      "In your browser's storage, automatically, as you work. Each applet keeps its own list. Clearing this site's data deletes them.",
  },
  {
    question: 'Which applet should I use?',
    answer:
      'Flat art if you want each colour printed in its own filament. Acrylic flat to paint if you want to print in black and white and colour it by hand with acrylic markers.',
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
    question: 'How many colours can my art have in Flat art?',
    answer:
      'As many as it shows. Each colour becomes one filament slot, and you can lower the count to merge similar colours.',
  },
  {
    question: 'What art works in Acrylic flat to paint?',
    answer:
      'Line art whose lines close into an outline. Any colours are fine: you sort each one into lines or base, and the print is always black lines on a white base.',
  },
  {
    question: 'Why was my SVG refused?',
    answer:
      "Text, gradients, patterns, embedded images, masks, filters and partial transparency aren't supported, and the message says which one it found. Convert text to paths before exporting. Acrylic flat to paint also refuses lines that leave a gap to the outside, and shows where each gap is.",
  },
  {
    question: 'How big can I print?',
    answer:
      "In Flat art the longest side can be 20 to 300 mm. In Acrylic flat to paint it starts at 20 mm, with no upper limit. The other side follows your art's proportions.",
  },
];

export const FINAL_CTA = {
  heading: 'Pick what to make',
} as const;

/** Social links join the footer once the accounts exist (task 50). */
export const FOOTER = {
  owner: 'StepStudio',
  summary: 'SVG art to editable STEP and 3MF files.',
  privacy: 'We care about your privacy, no data ever leaves your device.',
  rights: 'All rights reserved.',
  status: 'Free open beta',
  makeHeading: 'Make',
  supportHeading: 'Support',
  // The user's own address until StepStudio has one (set by the user, 2026-12-16).
  supportEmail: 'cjimenezber@gmail.com',
  supportNote: 'Bugs, questions and ideas',
} as const;
