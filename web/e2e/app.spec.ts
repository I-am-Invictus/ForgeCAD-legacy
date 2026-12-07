/**
 * ForgeCAD Phase 1 browser acceptance tests (PHASE_1.md §4).
 *
 * Runs against the production build served by `vite preview`
 * (playwright.config.ts). Prerequisites: `scripts/build-wasm.sh`
 * (regenerates public/pkg) and `npm run build`.
 *
 * The app exposes `window.__forge` (src/test-hooks.ts) which drives the
 * exact same command paths as the UI controls; DOM assertions cover what
 * a user sees.
 *
 * Concurrency note: hook commands read committed React state
 * (activeStudioId / doc). Real UI clicks are naturally separated by React
 * commits, but back-to-back `page.evaluate` calls are not, so every
 * mutation goes through the `fx` wrappers below which `settle()` first.
 */

/* eslint-disable @typescript-eslint/no-explicit-any --
 * page.evaluate callbacks are serialized into the browser context where
 * the spec's type imports do not apply; the hook surface is typed in
 * src/test-hooks.ts and mirrored structurally here. Tracking: replace
 * with a shared type import if the e2e suite grows beyond this file. */

import { expect, test, type Page } from '@playwright/test';

const HOOKS_WAIT = 30_000;

async function boot(page: Page): Promise<void> {
  await page.goto('/');
  await page.waitForFunction(() => (window as any).__forge?.ready === true, null, {
    timeout: HOOKS_WAIT,
  });
}

/**
 * Waits for React to commit pending state updates and run passive effects.
 *
 * Three animation frames span at least one commit + paint + effect flush:
 * rAF fires before paint, and React schedules its post-commit effects to run
 * as tasks between frames, so by the third frame `hooksState.current` (and
 * the DOM) reflect the latest mutation.
 */
async function settle(page: Page): Promise<void> {
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        let frames = 0;
        const tick = () => {
          frames += 1;
          if (frames < 3) requestAnimationFrame(tick);
          else resolve();
        };
        requestAnimationFrame(tick);
      }),
  );
}

/** Mutation hooks, each followed by a settle so the next command is consistent. */
const fx = {
  newDocument: (p: Page) =>
    p.evaluate(() => (window as any).__forge.newDocument()).then(() => settle(p)),
  addStudio: (p: Page) =>
    p.evaluate(() => (window as any).__forge.addStudio()).then(() => settle(p)),
  addBox: (p: Page) =>
    p.evaluate(() => (window as any).__forge.addBox()).then(() => settle(p)),
  addCylinder: (p: Page) =>
    p.evaluate(() => (window as any).__forge.addCylinder()).then(() => settle(p)),
  selectStudio: (p: Page, id: string) =>
    p
      .evaluate((i: string) => (window as any).__forge.selectStudio(i), id)
      .then(() => settle(p)),
  deleteBody: (p: Page, id: string) =>
    p
      .evaluate((i: string) => (window as any).__forge.deleteBody(i), id)
      .then(() => settle(p)),
  loadDocumentText: (p: Page, json: string) =>
    p
      .evaluate((j: string) => (window as any).__forge.loadDocumentText(j), json)
      .then(() => settle(p)),
};

/** Reads the active document snapshot from the engine. */
function getDoc(page: Page) {
  return page.evaluate(() => (window as any).__forge.getDoc());
}

/** Feature names of the active Part Studio, in history order. */
function activeFeatureNames(page: Page) {
  return page.evaluate(() => {
    const h: any = (window as any).__forge;
    const studio = h
      .getDoc()
      .part_studios.find((s: any) => s.id === h.getActiveStudioId());
    return studio.features.map((f: any) => f.name);
  });
}

/** Feature-tree names as rendered in the DOM, in order. */
async function domFeatureNames(page: Page): Promise<string[]> {
  return page
    .getByTestId('feature-tree')
    .locator('li')
    .evaluateAll((els) =>
      els.map((el) => el.querySelector('.feature-name')?.textContent ?? ''),
    );
}

/** Builds `studios` Part Studios each with `boxes` boxes + `cylinders` cylinders. */
async function buildDocument(
  page: Page,
  studios: number,
  boxes: number,
  cylinders: number,
): Promise<void> {
  for (let s = 1; s < studios; s += 1) {
    await fx.addStudio(page);
  }
  const studioIds: string[] = (await getDoc(page)).part_studios.map((s: any) => s.id);
  for (let s = 0; s < studios; s += 1) {
    await fx.selectStudio(page, studioIds[s]);
    for (let b = 0; b < boxes; b += 1) {
      await fx.addBox(page);
    }
    for (let c = 0; c < cylinders; c += 1) {
      await fx.addCylinder(page);
    }
  }
}

// ---------------------------------------------------------------------------
// AC-1.1 — multiple Part Studios, each with multiple independent bodies
// ---------------------------------------------------------------------------

test('AC-1.1 two Part Studios with two bodies each are created and displayed', async ({
  page,
}) => {
  await boot(page);
  await buildDocument(page, 2, 1, 1);

  const doc = await getDoc(page);
  expect(doc.part_studios).toHaveLength(2);
  for (const studio of doc.part_studios) {
    expect(studio.bodies).toHaveLength(2);
    expect(studio.features).toHaveLength(2);
  }
  // All four body IDs distinct.
  const bodyIds = doc.part_studios.flatMap((s: any) => s.bodies.map((b: any) => b.id));
  expect(new Set(bodyIds).size).toBe(4);

  // Every body is displayable: switching to each studio renders its 2 bodies.
  const studioIds = doc.part_studios.map((s: any) => s.id);
  for (const id of studioIds) {
    await fx.selectStudio(page, id);
    await expect
      .poll(() => page.evaluate(() => (window as any).__forge.getBodyMeshCount()), {
        timeout: 5000,
      })
      .toBe(2);
  }

  // Sidebar shows both studios and the active studio's parts.
  await expect(page.getByTestId('studio-list').locator('li')).toHaveCount(2);
  await expect(page.getByTestId('parts-list').locator('li')).toHaveCount(2);

  await page.screenshot({ path: test.info().outputPath('ac11-two-studios.png') });
});

// ---------------------------------------------------------------------------
// AC-1.2 — feature tree shows the ordered history per Part Studio
// ---------------------------------------------------------------------------

test('AC-1.2 feature tree displays ordered history and switches per Part Studio', async ({
  page,
}) => {
  await boot(page);

  // Studio 1: Box, Cylinder, Box → history [Box 1, Cylinder 1, Box 2].
  await fx.addBox(page);
  await fx.addCylinder(page);
  await fx.addBox(page);

  expect(await domFeatureNames(page)).toEqual(['Box 1', 'Cylinder 1', 'Box 2']);

  // The DOM order must match the engine's history order exactly.
  expect(await domFeatureNames(page)).toEqual(await activeFeatureNames(page));

  // Studio 2 gets one cylinder; its tree shows only its own history.
  await fx.addStudio(page);
  await fx.addCylinder(page);
  expect(await domFeatureNames(page)).toEqual(['Cylinder 1']);

  // Switching back to studio 1 shows its independent 3-entry history.
  const studio1Id = (await getDoc(page)).part_studios[0].id;
  await fx.selectStudio(page, studio1Id);
  expect(await domFeatureNames(page)).toEqual(['Box 1', 'Cylinder 1', 'Box 2']);
});

// ---------------------------------------------------------------------------
// AC-1.3 — viewport: orbit, pan, zoom, selection, highlight
// ---------------------------------------------------------------------------

test('AC-1.3 orbit/pan/zoom and body selection work in the viewport', async ({
  page,
}) => {
  await boot(page);
  await fx.addBox(page);
  await fx.addCylinder(page);

  const vp = page.getByTestId('viewport');
  const box = (await vp.boundingBox())!;
  const cx = box.x + box.width / 2;
  const cy = box.y + box.height / 2;

  const before = await page.evaluate(() => (window as any).__forge.getCameraState());

  // Orbit: middle drag.
  await page.mouse.move(cx, cy);
  await page.mouse.down({ button: 'middle' });
  await page.mouse.move(cx + 80, cy + 40, { steps: 6 });
  await page.mouse.up({ button: 'middle' });
  const afterOrbit = await page.evaluate(() => (window as any).__forge.getCameraState());
  expect(afterOrbit.position).not.toEqual(before.position);
  expect(afterOrbit.target).toEqual(before.target); // orbit keeps the target

  // Pan: Shift + middle drag (must change the target, not orbit).
  await page.keyboard.down('Shift');
  await page.mouse.down({ button: 'middle' });
  await page.mouse.move(cx + 20, cy - 30, { steps: 6 });
  await page.mouse.up({ button: 'middle' });
  await page.keyboard.up('Shift');
  const afterPan = await page.evaluate(() => (window as any).__forge.getCameraState());
  expect(afterPan.target).not.toEqual(afterOrbit.target);

  // Zoom: wheel (must change the radius).
  await page.mouse.move(cx, cy);
  await page.mouse.wheel(0, -300);
  const afterZoom = await page.evaluate(() => (window as any).__forge.getCameraState());
  expect(afterZoom.radius).not.toEqual(afterPan.radius);

  // Selection: click the first body's projected screen position.
  const bodyId = await page.evaluate(() => {
    const h: any = (window as any).__forge;
    return h.getDoc().part_studios.find((s: any) => s.id === h.getActiveStudioId())
      .bodies[0].id;
  });
  const pos = await page.evaluate(
    (id) => (window as any).__forge.getBodyScreenPosition(id),
    bodyId,
  );
  expect(pos).not.toBeNull();
  await page.mouse.click(pos.x, pos.y);
  await expect
    .poll(() => page.evaluate(() => (window as any).__forge.getSelectedBodyId()), {
      timeout: 5000,
    })
    .toBe(bodyId);

  // The parts list reflects the selection (UI contract for highlighting).
  await expect(page.locator('.part-item.selected')).toHaveCount(1);

  // Clicking empty space deselects.
  await page.mouse.click(box.x + 12, box.y + 12);
  await expect
    .poll(() => page.evaluate(() => (window as any).__forge.getSelectedBodyId()), {
      timeout: 5000,
    })
    .toBeNull();

  await page.screenshot({ path: test.info().outputPath('ac13-viewport.png') });
});

// ---------------------------------------------------------------------------
// AC-1.4 — browser save → reload round trip
// ---------------------------------------------------------------------------

test('AC-1.4 save and reload in the browser preserve document semantics', async ({
  page,
}) => {
  await boot(page);
  await buildDocument(page, 2, 1, 1);
  // Delete one body so the saved document is asymmetric (deletion persists).
  const victim = (await getDoc(page)).part_studios[1].bodies[0].id;
  await fx.deleteBody(page, victim);

  const saved = await page.evaluate(() => (window as any).__forge.saveDocumentText());
  const envelope = JSON.parse(saved);
  expect(envelope.format_version).toBe(1);
  expect(envelope.kernel.name).toBe('truck');
  const originalDoc = envelope.document;
  expect(originalDoc.part_studios[1].bodies).toHaveLength(1);

  // Reload the page (fresh engine, fresh UI) and open the saved file.
  await page.reload();
  await boot(page);
  await fx.loadDocumentText(page, saved);

  const reloaded = await getDoc(page);
  // Deep equality: Part Studios, bodies, history, parameters, IDs, order.
  expect(reloaded).toEqual(originalDoc);

  // Geometry was regenerated from the history: studio 1's 2 bodies render.
  await fx.selectStudio(page, reloaded.part_studios[0].id);
  await expect
    .poll(() => page.evaluate(() => (window as any).__forge.getBodyMeshCount()), {
      timeout: 5000,
    })
    .toBe(2);
});

// ---------------------------------------------------------------------------
// AC-1.5 — format version gate
// ---------------------------------------------------------------------------

test('AC-1.5 unsupported format version fails with a clear structured error', async ({
  page,
}) => {
  await boot(page);
  await fx.addBox(page);
  const saved = await page.evaluate(() => (window as any).__forge.saveDocumentText());

  // Tamper: claim a future format version.
  const tampered = JSON.parse(saved);
  tampered.format_version = 999;
  await fx.loadDocumentText(page, JSON.stringify(tampered));

  const banner = page.getByTestId('error-banner');
  await expect(banner).toBeVisible();
  await expect(banner).toContainText('version_too_new');
  await expect(banner).toContainText('999');

  // The previously open document is untouched (no silent data loss).
  const doc = await getDoc(page);
  expect(doc.part_studios[0].features).toHaveLength(1);

  // Malformed input also fails clearly.
  await fx.loadDocumentText(page, 'this is not a document');
  await expect(banner).toContainText('malformed');
});

// ---------------------------------------------------------------------------
// AC-1.8 (browser side) — body independence
// ---------------------------------------------------------------------------

test('AC-1.8 deleting one body leaves unrelated bodies intact', async ({ page }) => {
  await boot(page);
  // Studio 1: Box 1, Cylinder 1, Box 2 (added before studio 2 exists,
  // because addStudio activates the new studio).
  await fx.addBox(page);
  await fx.addCylinder(page);
  await fx.addBox(page);
  // Studio 2: one cylinder — must stay byte-identical throughout.
  await fx.addStudio(page);
  await fx.addCylinder(page);

  const before = await getDoc(page);
  expect(before.part_studios).toHaveLength(2);
  expect(before.part_studios[0].bodies).toHaveLength(3);
  expect(before.part_studios[1].bodies).toHaveLength(1);
  const victim = before.part_studios[0].bodies[1].id;
  await fx.deleteBody(page, victim);
  const after = await getDoc(page);

  // Studio 1: exactly the victim body (and its feature) are gone.
  expect(after.part_studios[0].bodies).toHaveLength(2);
  expect(after.part_studios[0].features).toHaveLength(2);
  expect(after.part_studios[0].bodies.map((b: any) => b.id)).not.toContain(victim);
  // Studio 2 is byte-identical.
  expect(after.part_studios[1]).toEqual(before.part_studios[1]);
  // Remaining bodies keep their IDs and provenance.
  for (const body of after.part_studios[0].bodies) {
    expect(
      after.part_studios[0].features.some((f: any) => f.id === body.created_by),
    ).toBe(true);
  }
  // Viewport shows the active studio (studio 2, 1 cylinder).
  await expect
    .poll(() => page.evaluate(() => (window as any).__forge.getBodyMeshCount()), {
      timeout: 5000,
    })
    .toBe(1);
});

// ---------------------------------------------------------------------------
// AC-1.7 — performance baselines (recorded in the handoff)
// ---------------------------------------------------------------------------

test('AC-1.7 performance baselines are measured and recorded', async ({ page }) => {
  await boot(page);

  const startup = await page.evaluate(() => {
    const h: any = (window as any).__forge;
    return {
      startupMs: h.measure.startupMs,
      firstRenderMs: h.measure.firstRenderMs,
      navigationToNowMs: performance.now(),
    };
  });

  const newDocMs = await page.evaluate(() => (window as any).__forge.benchNewDocument());
  await settle(page);

  // A representative document to load.
  await buildDocument(page, 2, 1, 1);
  const saved = await page.evaluate(() => (window as any).__forge.saveDocumentText());
  const openMs = await page.evaluate(
    (json) => (window as any).__forge.benchOpenDocument(json),
    saved,
  );
  await settle(page);

  // Mesh generation + transfer for one body.
  const bodyId = (await getDoc(page)).part_studios[0].bodies[0].id;
  const meshBench = await page.evaluate(
    (id) => (window as any).__forge.benchMesh(id, 0.01),
    bodyId,
  );

  // ≥10,000-triangle scene, then FPS while orbiting.
  await fx.newDocument(page);
  let triangles = 0;
  let added = 0;
  while (triangles < 10_000 && added < 60) {
    await fx.addCylinder(page);
    added += 1;
    triangles = await page.evaluate(() => (window as any).__forge.getTotalTriangles());
  }
  expect(triangles).toBeGreaterThanOrEqual(10_000);
  const fps = await page.evaluate(() => (window as any).__forge.measureFps(2000));

  const renderer = await page.evaluate(() => {
    const c = document.createElement('canvas');
    const gl = c.getContext('webgl2') || c.getContext('webgl');
    if (!gl) return 'unknown';
    const dbg = gl.getExtension('WEBGL_debug_renderer_info');
    return dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : 'unknown';
  });

  const results = {
    startup,
    newDocMs,
    openMs,
    meshBench,
    sceneTriangles: triangles,
    cylindersAdded: added,
    fpsOrbiting10k: fps,
    renderer,
  };
  console.log('PERF_BASELINES ' + JSON.stringify(results));
  test.info().annotations.push({
    type: 'perf',
    description: JSON.stringify(results),
  });
});
