/**
 * Application shell: engine lifecycle, document state, and the layout
 * (toolbar / sidebar / viewport).
 *
 * State rules:
 * - The engine (Rust) owns the document. React mirrors the snapshot the
 *   engine returns from each command; it never mutates model data itself.
 * - Every mutating command re-renders from the fresh snapshot.
 * - Failures surface as structured banners (kind + context), never silent.
 */

import { useCallback, useEffect, useRef, useState } from 'react';

import { Engine } from './engine';
import { Sidebar } from './components/Sidebar';
import { Toolbar } from './components/Toolbar';
import { pickDocumentFile, saveDocumentFile } from './persistence';
import type { ForgeTestHooks, ViewportApi } from './test-hooks';
import type { DocumentSnapshot, ForgeError, Vec3 } from './types';
import { normalizeError } from './types';
import { Viewport } from './viewport/Viewport';

const NEW_DOC_NAME = 'Untitled';

export default function App() {
  const [engine, setEngine] = useState<Engine | null>(null);
  const [initError, setInitError] = useState<ForgeError | null>(null);
  const [doc, setDoc] = useState<DocumentSnapshot | null>(null);
  const [activeStudioId, setActiveStudioId] = useState<string | null>(null);
  const [selectedBodyId, setSelectedBodyId] = useState<string | null>(null);
  const [error, setError] = useState<ForgeError | null>(null);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const viewportApi = useRef<ViewportApi | null>(null);
  // Set inside the boot effect (refs must not be written during render).
  const startupDoneMs = useRef(0);

  // -- engine boot -----------------------------------------------------------
  useEffect(() => {
    let cancelled = false;
    Engine.load()
      .then((eng) => {
        if (cancelled) return;
        setEngine(eng);
        try {
          const snapshot = eng.newDocument(NEW_DOC_NAME);
          setDoc(snapshot);
          setActiveStudioId(snapshot.part_studios[0]?.id ?? null);
          startupDoneMs.current = performance.now();
        } catch (e) {
          setError(normalizeError(e));
        }
      })
      .catch((e) => {
        if (!cancelled) setInitError(normalizeError(e));
      });
    return () => {
      cancelled = true;
    };
  }, []);

  // -- command helpers ---------------------------------------------------------

  const run = useCallback(
    (
      fn: (eng: Engine) => DocumentSnapshot,
      after?: (snapshot: DocumentSnapshot) => void,
    ) => {
      if (!engine) return;
      try {
        const snapshot = fn(engine);
        setDoc(snapshot);
        setError(null);
        after?.(snapshot);
      } catch (e) {
        setError(normalizeError(e));
      }
    },
    [engine],
  );

  const handleNew = useCallback(() => {
    run(
      (eng) => eng.newDocument(NEW_DOC_NAME),
      (snapshot) => {
        setActiveStudioId(snapshot.part_studios[0]?.id ?? null);
        setSelectedBodyId(null);
      },
    );
  }, [run]);

  /** Shared by the file-open flow and the automation hook. */
  const openDocumentText = useCallback(
    (json: string) => {
      if (!engine) return;
      try {
        const snapshot = engine.openDocument(json);
        setDoc(snapshot);
        setActiveStudioId(snapshot.part_studios[0]?.id ?? null);
        setSelectedBodyId(null);
        setError(null);
        setStatusMessage(
          `Opened "${snapshot.name}" (${snapshot.part_studios.length} Part Studios).`,
        );
      } catch (e) {
        setError(normalizeError(e));
      }
    },
    [engine],
  );

  const handleOpen = useCallback(async () => {
    if (!engine) return;
    try {
      const json = await pickDocumentFile();
      if (json === null) return;
      openDocumentText(json);
    } catch (e) {
      setError(normalizeError(e));
    }
  }, [engine, openDocumentText]);

  const handleSave = useCallback(async () => {
    if (!engine || !doc) return;
    try {
      const json = engine.saveJson();
      const outcome = await saveDocumentFile(doc.name, json);
      if (outcome === 'cancelled') return;
      setStatusMessage(
        outcome === 'saved'
          ? `Saved "${doc.name}.fcad".`
          : `"${doc.name}.fcad" downloaded (File System Access API unavailable).`,
      );
      setError(null);
    } catch (e) {
      setError(normalizeError(e));
    }
  }, [engine, doc]);

  const handleAddStudio = useCallback(() => {
    const n = (doc?.part_studios.length ?? 0) + 1;
    run(
      (eng) => eng.addPartStudio(`Part Studio ${n}`),
      (snapshot) => {
        setActiveStudioId(
          snapshot.part_studios[snapshot.part_studios.length - 1]?.id ?? null,
        );
        setSelectedBodyId(null);
      },
    );
  }, [doc, run]);

  const handleDeleteStudio = useCallback(
    (id: string) => {
      const wasActive = activeStudioId === id;
      run(
        (eng) => eng.deletePartStudio(id),
        (snapshot) => {
          if (wasActive) {
            setActiveStudioId(snapshot.part_studios[0]?.id ?? null);
            setSelectedBodyId(null);
          }
        },
      );
    },
    [activeStudioId, run],
  );

  /** Auto-places new seed features in a grid so bodies stay distinct. */
  const nextPlacement = useCallback((): Vec3 => {
    const count =
      doc?.part_studios.find((s) => s.id === activeStudioId)?.bodies.length ?? 0;
    return [(count % 4) * 35, Math.floor(count / 4) * 35, 0];
  }, [doc, activeStudioId]);

  const handleAddBox = useCallback(() => {
    if (!activeStudioId) return;
    run((eng) => eng.addBoxFeature(activeStudioId, [20, 20, 20], nextPlacement()));
  }, [activeStudioId, nextPlacement, run]);

  const handleAddCylinder = useCallback(() => {
    if (!activeStudioId) return;
    run((eng) => eng.addCylinderFeature(activeStudioId, 10, 30, nextPlacement()));
  }, [activeStudioId, nextPlacement, run]);

  const handleDeleteBody = useCallback(
    (id: string) => {
      run((eng) => eng.deleteBody(id));
      setSelectedBodyId((current) => (current === id ? null : current));
    },
    [run],
  );

  // -- test hooks (window.__forge) ---------------------------------------------
  //
  // The hook surface is stable (mounted once) and delegates to the latest
  // handlers via a ref, so E2E drives exactly the UI code paths.

  const hooksState = useRef({
    doc,
    activeStudioId,
    selectedBodyId,
    engine,
    handlers: {
      handleNew,
      handleAddStudio,
      handleDeleteStudio,
      handleAddBox,
      handleAddCylinder,
      handleDeleteBody,
      openDocumentText,
    },
  });
  // Keep the ref current after every committed render (refs must not be
  // written during render; the hooks read it only from event/automation
  // contexts, after effects have run).
  useEffect(() => {
    hooksState.current = {
      doc,
      activeStudioId,
      selectedBodyId,
      engine,
      handlers: {
        handleNew,
        handleAddStudio,
        handleDeleteStudio,
        handleAddBox,
        handleAddCylinder,
        handleDeleteBody,
        openDocumentText,
      },
    };
  });

  useEffect(() => {
    const requireEngine = (): Engine => {
      const eng = hooksState.current.engine;
      if (!eng) throw new Error('engine not ready');
      return eng;
    };
    const hooks: ForgeTestHooks = {
      get ready() {
        return hooksState.current.engine !== null;
      },
      // -- commands (same code path as the UI controls) ---------------------
      newDocument: (name?: string) => {
        void name; // hooks mirror the UI, which uses the default name
        hooksState.current.handlers.handleNew();
      },
      addStudio: () => hooksState.current.handlers.handleAddStudio(),
      deleteStudio: (id: string) => hooksState.current.handlers.handleDeleteStudio(id),
      addBox: () => hooksState.current.handlers.handleAddBox(),
      addCylinder: () => hooksState.current.handlers.handleAddCylinder(),
      deleteBody: (id: string) => hooksState.current.handlers.handleDeleteBody(id),
      selectStudio: (id: string) => {
        setActiveStudioId(id);
        setSelectedBodyId(null);
      },
      selectBody: (id: string | null) => setSelectedBodyId(id),
      loadDocumentText: (json: string) =>
        hooksState.current.handlers.openDocumentText(json),
      saveDocumentText: () => requireEngine().saveJson(),
      // -- queries -------------------------------------------------------------
      getDoc: () => hooksState.current.doc,
      getActiveStudioId: () => hooksState.current.activeStudioId,
      getSelectedBodyId: () => hooksState.current.selectedBodyId,
      getCameraState: () => viewportApi.current?.getCameraState() ?? null,
      getBodyMeshCount: () => viewportApi.current?.getBodyMeshCount() ?? 0,
      getRenderInfo: () =>
        viewportApi.current?.getRenderInfo() ?? { triangles: 0, calls: 0 },
      getTotalTriangles: () => viewportApi.current?.getTotalTriangles() ?? 0,
      getEngineInfo: () => {
        const eng = hooksState.current.engine;
        return eng
          ? {
              kernel: eng.kernelName(),
              formatVersion: eng.formatVersion(),
              appVersion: eng.appVersion(),
            }
          : { kernel: '', formatVersion: 0, appVersion: '' };
      },
      getBodyScreenPosition: (bodyId: string) =>
        viewportApi.current?.getBodyScreenPosition(bodyId) ?? null,
      // -- benchmarks (AC-1.7) --------------------------------------------------
      measure: {
        get startupMs() {
          return startupDoneMs.current;
        },
        get firstRenderMs() {
          return viewportApi.current?.getFirstRenderMs() ?? null;
        },
      },
      measureFps: (ms: number) =>
        new Promise<number>((resolve) => {
          let frames = 0;
          const t0 = performance.now();
          const tick = () => {
            frames += 1;
            viewportApi.current?.orbitStep(0.02);
            if (performance.now() - t0 < ms) {
              requestAnimationFrame(tick);
            } else {
              resolve((frames * 1000) / (performance.now() - t0));
            }
          };
          requestAnimationFrame(tick);
        }),
      benchNewDocument: () => {
        const eng = requireEngine();
        const t0 = performance.now();
        const snapshot = eng.newDocument('Bench');
        const ms = performance.now() - t0;
        // Keep app state consistent with the engine.
        setDoc(snapshot);
        setActiveStudioId(snapshot.part_studios[0]?.id ?? null);
        setSelectedBodyId(null);
        return ms;
      },
      benchOpenDocument: (json: string) => {
        const eng = requireEngine();
        const t0 = performance.now();
        const snapshot = eng.openDocument(json);
        const ms = performance.now() - t0;
        setDoc(snapshot);
        setActiveStudioId(snapshot.part_studios[0]?.id ?? null);
        setSelectedBodyId(null);
        return ms;
      },
      benchMesh: (bodyId: string, deflection: number) => {
        const eng = requireEngine();
        const t0 = performance.now();
        const mesh = eng.bodyMesh(bodyId, deflection);
        const ms = performance.now() - t0;
        return {
          ms,
          triangles: mesh.triangleCount,
          bytes:
            mesh.positions.byteLength + mesh.normals.byteLength + mesh.indices.byteLength,
        };
      },
    };
    window.__forge = hooks;
    return () => {
      delete window.__forge;
    };
  }, []);

  // -- render --------------------------------------------------------------------

  if (initError) {
    return (
      <div className="app" data-testid="app">
        <div className="error-banner fatal" data-testid="init-error" role="alert">
          <strong>engine failed to load</strong> — {initError.kind}: {initError.context}
          <div className="hint">
            Was the WASM engine built? Run <code>scripts/build-wasm.sh</code> first.
          </div>
        </div>
      </div>
    );
  }

  if (!engine) {
    return (
      <div className="app" data-testid="app">
        <div className="loading" data-testid="loading">
          loading Rust/WASM engine…
        </div>
      </div>
    );
  }

  const activeStudio = doc?.part_studios.find((s) => s.id === activeStudioId) ?? null;

  return (
    <div className="app" data-testid="app">
      <Toolbar
        engine={engine}
        doc={doc}
        error={error}
        statusMessage={statusMessage}
        onNew={handleNew}
        onOpen={handleOpen}
        onSave={handleSave}
        onDismissError={() => setError(null)}
        onDismissStatus={() => setStatusMessage(null)}
      />
      <div className="main">
        {doc && (
          <Sidebar
            doc={doc}
            engine={engine}
            activeStudioId={activeStudioId}
            selectedBodyId={selectedBodyId}
            onSelectStudio={(id) => {
              setActiveStudioId(id);
              setSelectedBodyId(null);
            }}
            onAddStudio={handleAddStudio}
            onDeleteStudio={handleDeleteStudio}
            onSelectBody={setSelectedBodyId}
            onDeleteBody={handleDeleteBody}
            onAddBox={handleAddBox}
            onAddCylinder={handleAddCylinder}
          />
        )}
        <main className="viewport-container">
          <Viewport
            engine={engine}
            studio={activeStudio}
            selectedBodyId={selectedBodyId}
            onSelectBody={setSelectedBodyId}
            apiRef={viewportApi}
          />
        </main>
      </div>
    </div>
  );
}
