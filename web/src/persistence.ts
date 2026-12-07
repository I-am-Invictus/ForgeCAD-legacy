/**
 * Document file persistence UX (PHASE_1.md §2.5, ADR-0004).
 *
 * File System Access API where supported; download/upload fallback
 * otherwise. Both paths produce/consume the same `.fcad` JSON text — the
 * engine does all parsing/validation, so this module never interprets
 * file contents.
 */

/** Minimal handle shape for the File System Access API (not fully in lib.dom). */
interface ForgeSaveHandle {
  createWritable(): Promise<{
    write(data: string): Promise<void>;
    close(): Promise<void>;
  }>;
}

interface ForgeOpenHandle {
  getFile(): Promise<File>;
}

type SavePicker = (options?: unknown) => Promise<ForgeSaveHandle>;
type OpenPicker = (options?: unknown) => Promise<ForgeOpenHandle[]>;

const FCAD_TYPES = [
  {
    description: 'ForgeCAD document',
    accept: { 'application/x-forgecad': ['.fcad'] },
  },
];

export type SaveOutcome = 'saved' | 'downloaded' | 'cancelled';

/**
 * Saves `json` as `${name}.fcad` using the File System Access API when
 * available, else a blob download. Returns the outcome; a user cancel is
 * `'cancelled'` (not an error).
 */
export async function saveDocumentFile(name: string, json: string): Promise<SaveOutcome> {
  const picker = (window as unknown as { showSaveFilePicker?: SavePicker })
    .showSaveFilePicker;
  if (picker) {
    try {
      const handle = await picker.call(window, {
        suggestedName: `${name}.fcad`,
        types: FCAD_TYPES,
      });
      const writable = await handle.createWritable();
      await writable.write(json);
      await writable.close();
      return 'saved';
    } catch (e) {
      if (e instanceof DOMException && e.name === 'AbortError') return 'cancelled';
      throw e;
    }
  }
  // Fallback: download.
  const blob = new Blob([json], { type: 'application/x-forgecad' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = `${name}.fcad`;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
  return 'downloaded';
}

/**
 * Prompts for a `.fcad` file and returns its text content, or `null` if
 * the user cancelled. Uses the File System Access API when available,
 * else a hidden file input.
 */
export async function pickDocumentFile(): Promise<string | null> {
  const picker = (window as unknown as { showOpenFilePicker?: OpenPicker })
    .showOpenFilePicker;
  if (picker) {
    try {
      const handles = await picker.call(window, { types: FCAD_TYPES });
      const file = await handles[0].getFile();
      return await file.text();
    } catch (e) {
      if (e instanceof DOMException && e.name === 'AbortError') return null;
      throw e;
    }
  }
  return new Promise<string | null>((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.fcad,.json';
    input.style.display = 'none';
    input.onchange = () => {
      const file = input.files?.[0];
      input.remove();
      if (!file) {
        resolve(null);
        return;
      }
      file.text().then(resolve);
    };
    document.body.appendChild(input);
    input.click();
  });
}
