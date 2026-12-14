import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Downloads } from '../downloads';
import { createFakeAcrylicEngineClient } from '../engine';
import type { AcrylicSettings, ColourInventory } from '../engine';
import { AcrylicSession, type AcrylicWork } from './acrylic-session.svelte';
import { ACRYLIC_DEFAULTS } from './utils/defaults';

/** A 12 × 12 white square inside a closed black frame 2 units wide. */
const FRAME =
  '<rect x="0" y="0" width="12" height="12" fill="#ffffff"/>' +
  '<rect x="0" y="0" width="12" height="2" fill="#000000"/>' +
  '<rect x="0" y="10" width="12" height="2" fill="#000000"/>' +
  '<rect x="0" y="0" width="2" height="12" fill="#000000"/>' +
  '<rect x="10" y="0" width="2" height="12" fill="#000000"/>';

function svgFile(content: string, name: string): File {
  return new File(
    [`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12">${content}</svg>`],
    name,
    { type: 'image/svg+xml' },
  );
}

/** Black lines on white: built without asking. */
const blackAndWhite = svgFile(FRAME, 'frame.svg');
/** Four colours: the user must choose roles first. */
const fourColours = svgFile(
  FRAME +
    '<rect x="3" y="3" width="3" height="6" fill="#ff0000"/>' +
    '<rect x="6" y="3" width="3" height="6" fill="#0000ff"/>',
  'colours.svg',
);

function settingsOf(session: AcrylicSession): AcrylicSettings {
  if (session.settings === null) throw new Error('no settings');
  return session.settings;
}

/** The art's longest side under the session's settings, in mm. */
function longestMm(session: AcrylicSession): number {
  const bounds = session.bounds;
  if (bounds === null) throw new Error('no bounds');
  return settingsOf(session).scale * Math.max(bounds.width, bounds.height);
}

/** `settings` with every colour given its suggested role. */
function withEveryRole(
  settings: AcrylicSettings,
  inventory: ColourInventory | null,
): AcrylicSettings {
  const colours = inventory?.colours ?? [];
  return {
    ...settings,
    roles: colours.map(({ colour, suggested }) => ({ colour, role: suggested })),
  };
}

/** An open session, with its background results finished. */
async function opened(file = blackAndWhite): Promise<AcrylicSession> {
  const session = new AcrylicSession(createFakeAcrylicEngineClient(), { delayMs: 100 });
  await session.open(file);
  await vi.runAllTimersAsync();
  return session;
}

describe('AcrylicSession', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('opens black lines on white and builds the model', async () => {
    const client = createFakeAcrylicEngineClient();
    const report = vi.spyOn(client, 'report');
    const session = new AcrylicSession(client, { delayMs: 100 });
    await session.open(blackAndWhite);
    expect(session.phase).toBe('ready');
    expect(session.progress).toBe('building');
    expect(session.name).toBe('frame');
    expect(session.verdict).toBe('ready');
    expect(session.settings?.roles).toEqual([]);
    expect(session.originalUrl).not.toBeNull();

    await vi.runAllTimersAsync();
    expect(report).toHaveBeenCalledOnce();
    expect(session.progress).toBe('idle');
    expect(session.report?.parts.map((p) => p.name)).toEqual(['Base', 'Lines']);
    expect(session.report?.colourWarning).toBe(false);
    expect(Math.max(session.report?.widthMm ?? 0, session.report?.heightMm ?? 0)).toBeCloseTo(200);
  });

  it("opens with the app's defaults, not the engine's: a 1 mm base and 200 mm", async () => {
    const client = createFakeAcrylicEngineClient();
    const setSettings = vi.spyOn(client, 'setSettings');
    const session = new AcrylicSession(client);
    await session.open(blackAndWhite);
    expect(ACRYLIC_DEFAULTS).toEqual({ baseHeight: 1, longestSide: 200 });
    expect(session.settings?.baseHeight).toBe(1);
    expect(longestMm(session)).toBeCloseTo(200);
    expect(setSettings).toHaveBeenCalledWith(session.settings);
  });

  it('builds nothing while the user must choose colour roles', async () => {
    const client = createFakeAcrylicEngineClient();
    const report = vi.spyOn(client, 'report');
    const session = new AcrylicSession(client, { delayMs: 100 });
    await session.open(fourColours);
    await vi.runAllTimersAsync();
    expect(session.phase).toBe('ready');
    expect(session.verdict).toBe('needsChoice');
    expect(session.inventory?.colours).toHaveLength(4);
    expect(session.report).toBeNull();
    expect(report).not.toHaveBeenCalled();
    expect(session.progress).toBe('idle');
  });

  it('builds once every colour has a role, with the colour warning', async () => {
    const session = await opened(fourColours);
    session.update(withEveryRole(settingsOf(session), session.inventory));
    expect(session.updating).toBe(true);
    await vi.runAllTimersAsync();
    expect(session.verdict).toBe('ready');
    expect(session.report?.colourWarning).toBe(true);
    expect(session.updating).toBe(false);
  });

  it('applies only the last of quick settings changes, after a pause', async () => {
    const session = await opened();
    const setSettings = vi.spyOn(session.client, 'setSettings');
    for (const baseHeight of [2, 3, 4]) session.update({ ...settingsOf(session), baseHeight });
    expect(session.settings?.baseHeight).toBe(4);
    expect(setSettings).not.toHaveBeenCalled();

    await vi.runAllTimersAsync();
    expect(setSettings).toHaveBeenCalledOnce();
    expect(setSettings).toHaveBeenCalledWith(expect.objectContaining({ baseHeight: 4 }));
    expect(session.updating).toBe(false);
  });

  it('a new size gives a new report', async () => {
    const session = await opened();
    const scale = settingsOf(session).scale;
    session.update({ ...settingsOf(session), scale: scale / 2 });
    await vi.runAllTimersAsync();
    expect(Math.max(session.report?.widthMm ?? 0, session.report?.heightMm ?? 0)).toBeCloseTo(100);
  });

  it('reports settings the engine rejects, keeping the last model', async () => {
    const session = await opened();
    const report = session.report;
    session.update({ ...settingsOf(session), baseHeight: 0.5 });
    await vi.runAllTimersAsync();
    expect(session.error).toMatch(/base height/);
    expect(session.phase).toBe('ready');
    expect(session.report).toBe(report);
  });

  it('fails with the reason when the SVG can’t be printed', async () => {
    const session = new AcrylicSession(createFakeAcrylicEngineClient());
    const text = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><text>Hi</text></svg>';
    await session.open(new File([text], 'words.svg', { type: 'image/svg+xml' }));
    expect(session.phase).toBe('failed');
    expect(session.error).toMatch(/text/);
    expect(session.report).toBeNull();
  });

  it('reopens saved work: settings and roles go to the engine and decide the verdict', async () => {
    const first = await opened(fourColours);
    const saved: AcrylicWork = {
      settings: {
        ...withEveryRole(settingsOf(first), first.inventory),
        lineHeight: 1.6,
        brightnessCutoff: 0.62,
      },
    };
    const session = new AcrylicSession(createFakeAcrylicEngineClient(), { delayMs: 100 });
    await session.open(fourColours, saved);
    await vi.runAllTimersAsync();
    expect(session.settings).toEqual(saved.settings);
    expect(session.verdict).toBe('ready');
    expect(session.report).not.toBeNull();
    expect(session.error).toBeNull();
  });

  it('falls back to the defaults when saved settings are refused, and says so', async () => {
    const first = await opened();
    const saved = { settings: { ...settingsOf(first), baseHeight: 0 } };
    const session = new AcrylicSession(createFakeAcrylicEngineClient());
    await session.open(blackAndWhite, saved);
    expect(session.phase).toBe('ready');
    expect(session.settings?.baseHeight).toBe(1);
    expect(longestMm(session)).toBeCloseTo(200);
    expect(session.error).toMatch(/saved settings/);
  });

  it('reports every change for autosave', async () => {
    const onchange = vi.fn<(work: AcrylicWork) => void>();
    const session = new AcrylicSession(createFakeAcrylicEngineClient(), { delayMs: 100, onchange });
    await session.open(blackAndWhite);
    expect(onchange).not.toHaveBeenCalled();
    session.update({ ...settingsOf(session), baseHeight: 2 });
    expect(onchange).toHaveBeenCalledOnce();
    expect(onchange.mock.lastCall?.[0].settings.baseHeight).toBe(2);
  });

  it('always fills holes in the base, whatever the saved or new settings say', async () => {
    const first = await opened();
    expect(first.settings?.fillBaseHoles).toBe(true);
    const saved = { settings: { ...settingsOf(first), fillBaseHoles: false, lineHeight: 1.6 } };
    const session = new AcrylicSession(createFakeAcrylicEngineClient(), { delayMs: 100 });
    const setSettings = vi.spyOn(session.client, 'setSettings');
    await session.open(blackAndWhite, saved);
    expect(session.settings).toEqual({ ...saved.settings, fillBaseHoles: true });
    expect(session.error).toBeNull();

    session.update({ ...settingsOf(session), fillBaseHoles: false });
    await vi.runAllTimersAsync();
    expect(session.settings?.fillBaseHoles).toBe(true);
    for (const [sent] of setSettings.mock.calls) expect(sent.fillBaseHoles).toBe(true);
  });

  it('downloads a 3MF and a STEP named after the file, and no SVG', async () => {
    const session = await opened();
    const save = vi.fn<(bytes: Uint8Array, fileName: string, mimeType: string) => void>();
    const downloads = new Downloads(session, { storage: null, save });
    await downloads.download('3mf');
    await downloads.download('step');
    expect(save.mock.calls.map(([, fileName]) => fileName)).toEqual([
      'frame-prusa.3mf',
      'frame.step',
    ]);
    await downloads.download('svg');
    expect(downloads.error).toMatch(/no SVG download/);
  });

  it('closes back to the upload screen', async () => {
    const session = await opened();
    session.close();
    expect(session.phase).toBe('empty');
    expect(session.originalUrl).toBeNull();
    expect(session.settings).toBeNull();
    expect(session.inventory).toBeNull();
    expect(session.report).toBeNull();
  });
});
