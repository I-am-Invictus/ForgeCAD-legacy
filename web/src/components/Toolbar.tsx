/**
 * Top toolbar: document actions (new/open/save), engine + format info,
 * and the structured error banner (PHASE_1.md §2.5: load errors are
 * surfaced honestly — version mismatches and malformed files show their
 * machine-readable kind and context).
 */

import type { Engine } from '../engine';
import type { DocumentSnapshot, ForgeError } from '../types';

export interface ToolbarProps {
  engine: Engine;
  doc: DocumentSnapshot | null;
  error: ForgeError | null;
  statusMessage: string | null;
  onNew: () => void;
  onOpen: () => void;
  onSave: () => void;
  onDismissError: () => void;
  onDismissStatus: () => void;
}

export function Toolbar({
  engine,
  doc,
  error,
  statusMessage,
  onNew,
  onOpen,
  onSave,
  onDismissError,
  onDismissStatus,
}: ToolbarProps) {
  return (
    <header className="toolbar" data-testid="toolbar">
      <div className="toolbar-left">
        <span className="brand">ForgeCAD</span>
        <button type="button" data-testid="new-document" onClick={onNew}>
          New
        </button>
        <button type="button" data-testid="open-document" onClick={onOpen}>
          Open…
        </button>
        <button
          type="button"
          data-testid="save-document"
          disabled={!doc}
          onClick={onSave}
        >
          Save…
        </button>
        {doc && (
          <span className="doc-name" data-testid="doc-name">
            {doc.name}
          </span>
        )}
      </div>
      <div className="toolbar-right">
        <span className="engine-info" data-testid="engine-info">
          kernel: {engine.kernelName()} · format v{engine.formatVersion()} · app{' '}
          {engine.appVersion()}
        </span>
      </div>
      {statusMessage && (
        <div className="status-banner" data-testid="status-banner" role="status">
          <span>{statusMessage}</span>
          <button type="button" className="icon-button" onClick={onDismissStatus}>
            ×
          </button>
        </div>
      )}
      {error && (
        <div className="error-banner" data-testid="error-banner" role="alert">
          <span>
            <strong>{error.kind}</strong>: {error.context}
          </span>
          <button
            type="button"
            className="icon-button"
            data-testid="dismiss-error"
            onClick={onDismissError}
          >
            ×
          </button>
        </div>
      )}
    </header>
  );
}
