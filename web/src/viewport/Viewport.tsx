/**
 * Central 3D viewport: renders kernel-tessellated body meshes + CAD edge
 * lines for the active Part Studio, with orbit/pan/zoom controls and
 * body selection/highlighting.
 *
 * Coordinate systems: the document/kernel space is +Z up (mm); the
 * three.js scene is +Y up. A root group rotated -90° about X maps CAD
 * (x, y, z) → three (x, z, −y), so all engine geometry is added in CAD
 * coordinates and rotated as one unit. The grid (three XZ plane) then
 * coincides with the document's Top reference plane.
 *
 * Three.js renders only — every vertex comes from the engine (AGENTS.md
 * §3.4).
 */

import { useEffect, useRef, type MutableRefObject } from 'react';
import * as THREE from 'three';

import type { Engine } from '../engine';
import type { PartStudio } from '../types';
import type { ViewportApi } from '../test-hooks';
import { ViewportControls } from './controls';

/** Linear tessellation deflection (mm) for render meshes. */
const DEFLECTION = 0.01;

const BODY_COLOR = 0xb8c4d0;
const BODY_COLOR_SELECTED = 0xf0a050;
const EDGE_COLOR = 0x2a2f38;
const EDGE_COLOR_SELECTED = 0x8a4a00;
const BACKGROUND = 0x14171c;

export interface ViewportProps {
  engine: Engine;
  studio: PartStudio | null;
  selectedBodyId: string | null;
  onSelectBody: (bodyId: string | null) => void;
  /** Filled by the viewport for the app-level test hooks. */
  apiRef: MutableRefObject<ViewportApi | null>;
}

interface BodyObject {
  mesh: THREE.Mesh;
  lines: THREE.LineSegments;
  triangles: number;
}

interface ViewportState {
  renderer: THREE.WebGLRenderer;
  scene: THREE.Scene;
  camera: THREE.PerspectiveCamera;
  controls: ViewportControls;
  root: THREE.Group;
  bodies: Map<string, BodyObject>;
  totalTriangles: number;
  firstRenderMs: number | null;
  disposed: boolean;
}

export function Viewport({
  engine,
  studio,
  selectedBodyId,
  onSelectBody,
  apiRef,
}: ViewportProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const stateRef = useRef<ViewportState | null>(null);
  // Keep the latest callbacks without re-running the setup effect.
  const onSelectRef = useRef(onSelectBody);
  useEffect(() => {
    onSelectRef.current = onSelectBody;
  });
  const studioKey = studio
    ? `${studio.id}:${studio.bodies.map((b) => b.id).join(',')}`
    : '';

  // -- one-time three.js setup ------------------------------------------------
  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;

    const renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setPixelRatio(window.devicePixelRatio);
    renderer.setSize(container.clientWidth, container.clientHeight);
    container.appendChild(renderer.domElement);

    const scene = new THREE.Scene();
    scene.background = new THREE.Color(BACKGROUND);

    const camera = new THREE.PerspectiveCamera(
      45,
      container.clientWidth / Math.max(1, container.clientHeight),
      0.1,
      100_000,
    );

    scene.add(new THREE.AmbientLight(0xffffff, 0.55));
    const dir = new THREE.DirectionalLight(0xffffff, 1.6);
    dir.position.set(10, 20, 15);
    scene.add(dir);

    // Grid on the document Top plane (three XZ == CAD XY after root rotation).
    const grid = new THREE.GridHelper(400, 40, 0x3a4150, 0x262b34);
    scene.add(grid);

    // Root group: CAD +Z up → three +Y up. Origin axes live inside it.
    const root = new THREE.Group();
    root.rotation.x = -Math.PI / 2;
    scene.add(root);
    root.add(makeOriginAxes(20));

    const controls = new ViewportControls(renderer.domElement, camera);

    const state = {
      renderer,
      scene,
      camera,
      controls,
      root,
      bodies: new Map<string, BodyObject>(),
      totalTriangles: 0,
      firstRenderMs: null as number | null,
      disposed: false,
    };
    stateRef.current = state;

    // Click-to-select (left button, not a drag).
    const dom = renderer.domElement;
    const onPointerUp = (e: PointerEvent) => {
      if (e.button !== 0 || controls.dragDistance > 5) return;
      const rect = dom.getBoundingClientRect();
      const ndc = new THREE.Vector2(
        ((e.clientX - rect.left) / rect.width) * 2 - 1,
        -((e.clientY - rect.top) / rect.height) * 2 + 1,
      );
      const raycaster = new THREE.Raycaster();
      raycaster.setFromCamera(ndc, camera);
      const meshes = [...state.bodies.values()].map((b) => b.mesh);
      const hits = raycaster.intersectObjects(meshes, false);
      onSelectRef.current(
        hits.length > 0 ? (hits[0].object.userData.bodyId as string) : null,
      );
    };
    dom.addEventListener('pointerup', onPointerUp);

    const resize = () => {
      if (state.disposed) return;
      const w = container.clientWidth;
      const h = Math.max(1, container.clientHeight);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h);
    };
    const observer = new ResizeObserver(resize);
    observer.observe(container);

    const t0 = performance.now();
    const animate = () => {
      if (state.disposed) return;
      requestAnimationFrame(animate);
      renderer.render(scene, camera);
      if (state.firstRenderMs === null) {
        state.firstRenderMs = performance.now() - t0;
      }
    };
    animate();

    // Test/automation API (consumed by window.__forge in App).
    apiRef.current = {
      getCameraState: () => state.controls.state(),
      getBodyMeshCount: () => state.bodies.size,
      getRenderInfo: () => ({
        triangles: state.renderer.info.render.triangles,
        calls: state.renderer.info.render.calls,
      }),
      getTotalTriangles: () => state.totalTriangles,
      getFirstRenderMs: () => state.firstRenderMs,
      getBodyScreenPosition: (bodyId: string) => {
        const obj = state.bodies.get(bodyId);
        if (!obj) return null;
        const box = new THREE.Box3().setFromObject(obj.mesh);
        if (box.isEmpty()) return null;
        const projected = box.getCenter(new THREE.Vector3()).project(state.camera);
        const rect = state.renderer.domElement.getBoundingClientRect();
        return {
          x: rect.left + ((projected.x + 1) / 2) * rect.width,
          y: rect.top + ((1 - projected.y) / 2) * rect.height,
        };
      },
      orbitStep: (dTheta: number) => {
        state.controls.orbitBy(dTheta * 100, 0);
        state.controls.apply();
      },
    };

    return () => {
      state.disposed = true;
      dom.removeEventListener('pointerup', onPointerUp);
      observer.disconnect();
      controls.dispose();
      clearBodies(state);
      renderer.dispose();
      container.removeChild(renderer.domElement);
      stateRef.current = null;
      apiRef.current = null;
    };
  }, [engine, apiRef]);

  // -- rebuild body geometry when the active studio's bodies change ----------
  useEffect(() => {
    const state = stateRef.current;
    if (!state || !studio) return;
    clearBodies(state);
    for (const body of studio.bodies) {
      try {
        const obj = buildBodyObject(engine, body.id);
        state.root.add(obj.mesh);
        state.root.add(obj.lines);
        state.bodies.set(body.id, obj);
        state.totalTriangles += obj.triangles;
      } catch (e) {
        // A body whose geometry cannot be built must not take down the
        // viewport; surface it and continue with the rest.
        console.error(`viewport: failed to build body ${body.id}`, e);
      }
    }
    // Frame the scene when switching Part Studios (not on every add).
    const box = new THREE.Box3().setFromObject(state.root);
    if (!box.isEmpty()) state.controls.fitBox(box);
  }, [engine, studioKey, studio]);

  // -- selection highlight ----------------------------------------------------
  useEffect(() => {
    const state = stateRef.current;
    if (!state) return;
    for (const [id, obj] of state.bodies) {
      const selected = id === selectedBodyId;
      const mat = obj.mesh.material as THREE.MeshLambertMaterial;
      mat.color.setHex(selected ? BODY_COLOR_SELECTED : BODY_COLOR);
      (obj.lines.material as THREE.LineBasicMaterial).color.setHex(
        selected ? EDGE_COLOR_SELECTED : EDGE_COLOR,
      );
    }
  }, [selectedBodyId, studioKey]);

  return <div className="viewport" ref={containerRef} data-testid="viewport" />;
}

function buildBodyObject(engine: Engine, bodyId: string): BodyObject {
  const mesh = engine.bodyMesh(bodyId, DEFLECTION);
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute('position', new THREE.BufferAttribute(mesh.positions, 3));
  geometry.setAttribute('normal', new THREE.BufferAttribute(mesh.normals, 3));
  geometry.setIndex(new THREE.BufferAttribute(mesh.indices, 1));
  const material = new THREE.MeshLambertMaterial({ color: BODY_COLOR });
  const meshObj = new THREE.Mesh(geometry, material);
  meshObj.userData.bodyId = bodyId;

  const edgeData = engine.bodyEdges(bodyId);
  const lineGeometry = new THREE.BufferGeometry();
  lineGeometry.setAttribute(
    'position',
    new THREE.BufferAttribute(new Float32Array(edgeData), 3),
  );
  const lines = new THREE.LineSegments(
    lineGeometry,
    new THREE.LineBasicMaterial({ color: EDGE_COLOR }),
  );

  return { mesh: meshObj, lines, triangles: mesh.triangleCount };
}

function clearBodies(state: ViewportState): void {
  for (const obj of state.bodies.values()) {
    state.root.remove(obj.mesh);
    state.root.remove(obj.lines);
    obj.mesh.geometry.dispose();
    (obj.mesh.material as THREE.Material).dispose();
    obj.lines.geometry.dispose();
    (obj.lines.material as THREE.Material).dispose();
  }
  state.bodies.clear();
  state.totalTriangles = 0;
}

/** Origin axes in CAD coordinates (inside the rotated root group). */
function makeOriginAxes(length: number): THREE.Group {
  const group = new THREE.Group();
  const axes: Array<[THREE.Vector3, number]> = [
    [new THREE.Vector3(length, 0, 0), 0xd95a4a], // CAD +X red
    [new THREE.Vector3(0, length, 0), 0x59b36a], // CAD +Y green
    [new THREE.Vector3(0, 0, length), 0x4a90d9], // CAD +Z blue
  ];
  for (const [end, color] of axes) {
    const geometry = new THREE.BufferGeometry().setFromPoints([
      new THREE.Vector3(0, 0, 0),
      end,
    ]);
    group.add(new THREE.Line(geometry, new THREE.LineBasicMaterial({ color })));
  }
  return group;
}
