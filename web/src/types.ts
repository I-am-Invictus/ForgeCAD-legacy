/**
 * TypeScript mirrors of the Rust document model (`forge-doc`), matching
 * the JSON snapshot produced by `Engine::document_json` (serde
 * externally-tagged enums). The UI renders from these snapshots; the
 * engine holds the truth.
 */

export type Vec3 = [number, number, number];

/** serde representation of `forge_doc::FeatureStatus`. */
export type FeatureStatus = 'UpToDate' | 'RecomputeNeeded' | { Errored: string };

/** serde representation of `forge_doc::FeatureKind` (Phase 1 seeds). */
export type FeatureKind =
  | { Box: { size: Vec3; position: Vec3 } }
  | { Cylinder: { radius: number; height: number; position: Vec3 } };

export interface Feature {
  id: string;
  name: string;
  kind: FeatureKind;
  outputs: string[];
  status: FeatureStatus;
}

export interface Body {
  id: string;
  name: string;
  created_by: string;
}

export interface ReferencePlane {
  name: string;
  origin: Vec3;
  normal: Vec3;
}

export interface ReferenceGeometry {
  origin: Vec3;
  planes: ReferencePlane[];
}

export interface PartStudio {
  id: string;
  name: string;
  features: Feature[];
  bodies: Body[];
  reference: ReferenceGeometry;
}

export interface DocumentSnapshot {
  id: string;
  name: string;
  part_studios: PartStudio[];
}

/** Structured error crossing the WASM boundary (see forge-wasm `error_js`). */
export interface ForgeError {
  kind: string;
  context: string;
  message?: string;
}

/** Normalizes anything thrown by an engine call into a ForgeError. */
export function normalizeError(e: unknown): ForgeError {
  if (e && typeof e === 'object' && 'kind' in e && 'context' in e) {
    const err = e as ForgeError;
    return { kind: String(err.kind), context: String(err.context), message: err.message };
  }
  const msg = e instanceof Error ? e.message : String(e);
  return { kind: 'unknown', context: msg };
}

/** Human-readable label for a feature kind (UI display only). */
export function featureKindLabel(kind: FeatureKind): string {
  if ('Box' in kind) return 'Box';
  return 'Cylinder';
}

/** One-line parameter summary for a feature (UI display only). */
export function featureParamsSummary(kind: FeatureKind): string {
  if ('Box' in kind) {
    const [sx, sy, sz] = kind.Box.size;
    return `${fmt(sx)} × ${fmt(sy)} × ${fmt(sz)} mm`;
  }
  return `r=${fmt(kind.Cylinder.radius)} h=${fmt(kind.Cylinder.height)} mm`;
}

function fmt(v: number): string {
  return Number.isInteger(v) ? String(v) : v.toFixed(2);
}
