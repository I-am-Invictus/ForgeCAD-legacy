/**
 * Test/automation hook types (PHASE_1.md §5: automate browser
 * verification where practical). The app exposes `window.__forge`
 * (see App.tsx); Playwright specs drive and assert through it plus the
 * DOM. Hooks are development/verification aids, not product UI.
 */

import type { DocumentSnapshot } from './types';

/** API surface the Viewport registers for the app-level hooks. */
export interface ViewportApi {
  getCameraState(): {
    position: [number, number, number];
    target: [number, number, number];
    radius: number;
  };
  getBodyMeshCount(): number;
  getRenderInfo(): { triangles: number; calls: number };
  getTotalTriangles(): number;
  getFirstRenderMs(): number | null;
  /** Screen position (client px) of a body's projected bounding-box center. */
  getBodyScreenPosition(bodyId: string): { x: number; y: number } | null;
  /** Applies a small orbit delta (FPS measurement simulates interaction). */
  orbitStep: (dTheta: number) => void;
}

/** The full `window.__forge` surface. */
export interface ForgeTestHooks {
  ready: boolean;
  // -- commands (same code path as the UI controls) ------------------------
  newDocument(name?: string): void;
  addStudio(): void;
  deleteStudio(id: string): void;
  addBox(): void;
  addCylinder(): void;
  deleteBody(id: string): void;
  selectStudio(id: string): void;
  selectBody(id: string | null): void;
  /** Same code path as the file-open flow, minus the OS picker. */
  loadDocumentText(json: string): void;
  saveDocumentText(): string;
  // -- queries ---------------------------------------------------------------
  getDoc(): DocumentSnapshot | null;
  getActiveStudioId(): string | null;
  getSelectedBodyId(): string | null;
  getCameraState(): ReturnType<ViewportApi['getCameraState']> | null;
  getBodyMeshCount(): number;
  getRenderInfo(): { triangles: number; calls: number };
  getTotalTriangles(): number;
  getEngineInfo(): { kernel: string; formatVersion: number; appVersion: string };
  getBodyScreenPosition(bodyId: string): { x: number; y: number } | null;
  // -- benchmarks (AC-1.7) ----------------------------------------------------
  measure: { startupMs: number; firstRenderMs: number | null };
  /** Measures render FPS over `ms` while orbiting. */
  measureFps(ms: number): Promise<number>;
  /** ms to create a fresh document (engine-side, synchronous). */
  benchNewDocument(): number;
  /** ms to load+validate+evaluate the given `.fcad` JSON. */
  benchOpenDocument(json: string): number;
  /** ms to tessellate+transfer one body's mesh; bytes = typed-array size. */
  benchMesh(
    bodyId: string,
    deflection: number,
  ): {
    ms: number;
    triangles: number;
    bytes: number;
  };
}

declare global {
  interface Window {
    __forge?: ForgeTestHooks;
  }
}
