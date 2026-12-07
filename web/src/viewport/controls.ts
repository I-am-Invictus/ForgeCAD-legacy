/**
 * Modular viewport camera controls (PHASE_1.md §2.4).
 *
 * SolidWorks-like conventions by default:
 *
 * | input                | action |
 * |----------------------|--------|
 * | middle drag          | orbit  |
 * | Shift + middle drag  | pan    |
 * | Ctrl + middle drag   | zoom   |
 * | right drag           | pan    |
 * | wheel                | zoom   |
 *
 * Bindings are data ({@link ControlBinding}) so a later phase can
 * remap/customize input without touching the controller internals. The
 * controller owns camera *state* (target + spherical coordinates); the
 * renderer applies it each frame. Programmatic `orbitBy`/`panBy`/`zoomBy`
 * exist for tests and future UI gizmos.
 */

import * as THREE from 'three';

export type ControlAction = 'orbit' | 'pan' | 'zoom';

export interface ControlBinding {
  /** Pointer button (0 left, 1 middle, 2 right). */
  button: number;
  /** Required held modifiers (all must be down). */
  modifiers?: ReadonlyArray<'shift' | 'ctrl' | 'alt' | 'meta'>;
  action: ControlAction;
}

/** Default SolidWorks-like bindings (see table above).
 *
 * Order matters: `matchAction` returns the *first* binding whose button
 * matches and whose required modifiers are all held, and a binding with no
 * required modifiers matches any press of that button. Modifier-specific
 * bindings must therefore precede the bare-button fallback, or Shift/Ctrl +
 * middle drag would be swallowed by plain orbit.
 */
export const DEFAULT_BINDINGS: ReadonlyArray<ControlBinding> = [
  { button: 1, modifiers: ['shift'], action: 'pan' },
  { button: 1, modifiers: ['ctrl'], action: 'zoom' },
  { button: 1, modifiers: [], action: 'orbit' },
  { button: 2, modifiers: [], action: 'pan' },
];

/** Speed factors (radians/px for orbit, world-units/px for pan, zoom factor). */
export interface ControlSpeeds {
  orbit: number;
  pan: number;
  zoom: number;
  wheelZoom: number;
}

const DEFAULT_SPEEDS: ControlSpeeds = {
  orbit: 0.005,
  pan: 0.0015,
  zoom: 0.005,
  wheelZoom: 0.001,
};

const MIN_RADIUS = 1;
const MAX_RADIUS = 100_000;
const PHI_EPS = 0.05;

export class ViewportControls {
  /** Camera look-at point (world space). */
  readonly target = new THREE.Vector3();
  /** Spherical camera state around `target`. */
  radius = 100;
  phi = Math.PI / 3; // polar angle from +Y (three.js up)
  theta = Math.PI / 4; // azimuth around +Y

  private bindings: ReadonlyArray<ControlBinding>;
  private speeds: ControlSpeeds;
  private dom: HTMLElement;
  private camera: THREE.PerspectiveCamera;
  private activeAction: ControlAction | null = null;
  private lastX = 0;
  private lastY = 0;
  private disposers: Array<() => void> = [];

  /** Set while a pointer is down; consumed by the click detector. */
  dragDistance = 0;

  constructor(
    dom: HTMLElement,
    camera: THREE.PerspectiveCamera,
    bindings: ReadonlyArray<ControlBinding> = DEFAULT_BINDINGS,
    speeds: Partial<ControlSpeeds> = {},
  ) {
    this.dom = dom;
    this.camera = camera;
    this.bindings = bindings;
    this.speeds = { ...DEFAULT_SPEEDS, ...speeds };
    this.attach();
    this.apply();
  }

  private attach(): void {
    const onPointerDown = (e: PointerEvent) => {
      this.dom.setPointerCapture(e.pointerId);
      this.lastX = e.clientX;
      this.lastY = e.clientY;
      this.dragDistance = 0;
      this.activeAction = this.matchAction(e);
    };
    const onPointerMove = (e: PointerEvent) => {
      if (this.activeAction === null) return;
      const dx = e.clientX - this.lastX;
      const dy = e.clientY - this.lastY;
      this.lastX = e.clientX;
      this.lastY = e.clientY;
      this.dragDistance += Math.abs(dx) + Math.abs(dy);
      switch (this.activeAction) {
        case 'orbit':
          this.orbitBy(dx, dy);
          break;
        case 'pan':
          this.panBy(dx, dy);
          break;
        case 'zoom':
          this.zoomBy(dx + dy);
          break;
      }
      this.apply();
    };
    const onPointerUp = (e: PointerEvent) => {
      this.dom.releasePointerCapture(e.pointerId);
      this.activeAction = null;
    };
    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      this.zoomBy(e.deltaY * this.speeds.wheelZoom * 60);
      this.apply();
    };
    const onContextMenu = (e: MouseEvent) => e.preventDefault();

    this.dom.addEventListener('pointerdown', onPointerDown);
    this.dom.addEventListener('pointermove', onPointerMove);
    this.dom.addEventListener('pointerup', onPointerUp);
    this.dom.addEventListener('pointercancel', onPointerUp);
    this.dom.addEventListener('wheel', onWheel, { passive: false });
    this.dom.addEventListener('contextmenu', onContextMenu);
    this.disposers.push(() => {
      this.dom.removeEventListener('pointerdown', onPointerDown);
      this.dom.removeEventListener('pointermove', onPointerMove);
      this.dom.removeEventListener('pointerup', onPointerUp);
      this.dom.removeEventListener('pointercancel', onPointerUp);
      this.dom.removeEventListener('wheel', onWheel);
      this.dom.removeEventListener('contextmenu', onContextMenu);
    });
  }

  private matchAction(e: PointerEvent): ControlAction | null {
    for (const b of this.bindings) {
      if (b.button !== e.button) continue;
      const mods = b.modifiers ?? [];
      const held = mods.every((m) =>
        m === 'shift'
          ? e.shiftKey
          : m === 'ctrl'
            ? e.ctrlKey
            : m === 'alt'
              ? e.altKey
              : e.metaKey,
      );
      if (held) return b.action;
    }
    return null;
  }

  /** Orbits by pixel deltas (SolidWorks: middle drag rotates). */
  orbitBy(dxPixels: number, dyPixels: number): void {
    this.theta -= dxPixels * this.speeds.orbit;
    this.phi -= dyPixels * this.speeds.orbit;
    this.phi = Math.min(Math.PI - PHI_EPS, Math.max(PHI_EPS, this.phi));
  }

  /** Pans the target in the camera's image plane (world units per pixel). */
  panBy(dxPixels: number, dyPixels: number): void {
    const scale = this.radius * this.speeds.pan;
    const right = new THREE.Vector3().setFromMatrixColumn(this.camera.matrix, 0);
    const up = new THREE.Vector3().setFromMatrixColumn(this.camera.matrix, 1);
    this.target.addScaledVector(right, -dxPixels * scale);
    this.target.addScaledVector(up, dyPixels * scale);
  }

  /** Zooms (dollies) by a signed amount; positive moves the camera away. */
  zoomBy(amount: number): void {
    this.radius = Math.min(
      MAX_RADIUS,
      Math.max(MIN_RADIUS, this.radius * (1 + amount * this.speeds.zoom)),
    );
  }

  /** Frames a world-space bounding box (fit-to-view). */
  fitBox(box: THREE.Box3): void {
    if (box.isEmpty()) return;
    const center = box.getCenter(new THREE.Vector3());
    const size = box.getSize(new THREE.Vector3()).length();
    this.target.copy(center);
    this.radius = Math.max(MIN_RADIUS, size * 1.4);
    this.apply();
  }

  /** Writes the spherical state into the camera. Call after any change. */
  apply(): void {
    const offset = new THREE.Vector3().setFromSpherical(
      new THREE.Spherical(this.radius, this.phi, this.theta),
    );
    this.camera.position.copy(this.target).add(offset);
    this.camera.lookAt(this.target);
    this.camera.updateMatrixWorld();
  }

  /** Current camera state snapshot (tests/debug hooks). */
  state(): {
    position: [number, number, number];
    target: [number, number, number];
    radius: number;
  } {
    return {
      position: [this.camera.position.x, this.camera.position.y, this.camera.position.z],
      target: [this.target.x, this.target.y, this.target.z],
      radius: this.radius,
    };
  }

  dispose(): void {
    this.disposers.forEach((d) => d());
    this.disposers = [];
  }
}
