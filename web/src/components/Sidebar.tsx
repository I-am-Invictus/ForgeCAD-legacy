/**
 * Left sidebar: Part Studio navigation, the active Part Studio's feature
 * tree (one shared ordered history), and its independent Parts list.
 *
 * The feature tree displays the history in order; the Parts list displays
 * the bodies the history created. Both read from the engine snapshot —
 * the UI holds no model truth.
 */

import type { Engine } from '../engine';
import type { DocumentSnapshot, PartStudio } from '../types';
import { featureKindLabel, featureParamsSummary } from '../types';

export interface SidebarProps {
  doc: DocumentSnapshot;
  engine: Engine;
  activeStudioId: string | null;
  selectedBodyId: string | null;
  onSelectStudio: (id: string) => void;
  onAddStudio: () => void;
  onDeleteStudio: (id: string) => void;
  onSelectBody: (id: string | null) => void;
  onDeleteBody: (id: string) => void;
  onAddBox: () => void;
  onAddCylinder: () => void;
}

export function Sidebar({
  doc,
  activeStudioId,
  selectedBodyId,
  onSelectStudio,
  onAddStudio,
  onDeleteStudio,
  onSelectBody,
  onDeleteBody,
  onAddBox,
  onAddCylinder,
}: SidebarProps) {
  const active = doc.part_studios.find((s) => s.id === activeStudioId) ?? null;

  return (
    <aside className="sidebar" data-testid="sidebar">
      <section className="panel">
        <h2>Part Studios</h2>
        <ul className="studio-list" data-testid="studio-list">
          {doc.part_studios.map((studio) => (
            <li key={studio.id}>
              <button
                type="button"
                className={`studio-item${studio.id === activeStudioId ? ' active' : ''}`}
                data-testid={`studio-${studio.name}`}
                onClick={() => onSelectStudio(studio.id)}
              >
                {studio.name}
                <span className="studio-count">{studio.bodies.length} bodies</span>
              </button>
              <button
                type="button"
                className="icon-button"
                title={`Delete ${studio.name}`}
                data-testid={`delete-studio-${studio.name}`}
                onClick={() => onDeleteStudio(studio.id)}
              >
                ×
              </button>
            </li>
          ))}
        </ul>
        <button type="button" data-testid="add-studio" onClick={onAddStudio}>
          + Part Studio
        </button>
      </section>

      <section className="panel">
        <h2>Feature Tree — {active ? active.name : 'no Part Studio'}</h2>
        {active ? (
          <ol className="feature-tree" data-testid="feature-tree">
            {active.features.map((feature, index) => (
              <li key={feature.id} data-testid={`feature-${index}`}>
                <button
                  type="button"
                  className="feature-item"
                  title={featureParamsSummary(feature.kind)}
                  onClick={() =>
                    onSelectBody(feature.outputs.length === 1 ? feature.outputs[0] : null)
                  }
                >
                  <span className="feature-index">{index + 1}</span>
                  <span className="feature-name">{feature.name}</span>
                  <span className="feature-kind">{featureKindLabel(feature.kind)}</span>
                  <FeatureStatusBadge status={feature.status} />
                </button>
              </li>
            ))}
            {active.features.length === 0 && (
              <li className="empty-note">empty history</li>
            )}
          </ol>
        ) : (
          <p className="empty-note">select or add a Part Studio</p>
        )}
        {active && (
          <div className="feature-actions">
            <button type="button" data-testid="add-box" onClick={onAddBox}>
              + Box
            </button>
            <button type="button" data-testid="add-cylinder" onClick={onAddCylinder}>
              + Cylinder
            </button>
          </div>
        )}
      </section>

      <section className="panel">
        <h2>Parts — {active ? active.name : ''}</h2>
        {active ? (
          <ul className="parts-list" data-testid="parts-list">
            {active.bodies.map((body) => (
              <li key={body.id}>
                <button
                  type="button"
                  className={`part-item${body.id === selectedBodyId ? ' selected' : ''}`}
                  data-testid={`part-${body.name}`}
                  onClick={() =>
                    onSelectBody(body.id === selectedBodyId ? null : body.id)
                  }
                >
                  {body.name}
                </button>
                <button
                  type="button"
                  className="icon-button"
                  title={`Delete ${body.name}`}
                  data-testid={`delete-part-${body.name}`}
                  onClick={() => onDeleteBody(body.id)}
                >
                  ×
                </button>
              </li>
            ))}
            {active.bodies.length === 0 && <li className="empty-note">no bodies</li>}
          </ul>
        ) : (
          <p className="empty-note">—</p>
        )}
      </section>
    </aside>
  );
}

function FeatureStatusBadge({
  status,
}: {
  status: PartStudio['features'][number]['status'];
}) {
  if (status === 'UpToDate') return null;
  const label = status === 'RecomputeNeeded' ? 'recompute' : `errored: ${status.Errored}`;
  return <span className="status-badge">{label}</span>;
}
