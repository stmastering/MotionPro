import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import RenderedPreview from "./RenderedPreview";
import Slider from "./components/Slider";

type View = "develop" | "library";
const isRawFile = (name: string) => /\.(arw|cr2|cr3|dng|nef|nrw|orf|pef|raf|raw|rw2|srw)$/i.test(name);
const isRasterFile = (name: string) => /\.(jpe?g|png|webp|bmp|tiff?)$/i.test(name);
type RawFileMetadata = { make: string; model: string; lens: string | null; iso: number | null; capturedAt: string | null; orientation: number | null };
type Adjustments = {
  exposure: number;
  contrast: number;
  highlights: number;
  shadows: number;
  whites: number;
  blacks: number;
  temperature: number;
  tint: number;
  saturation: number;
  vibrance: number;
};

const initialAdjustments: Adjustments = {
  exposure: 0,
  contrast: 0,
  highlights: 0,
  shadows: 0,
  whites: 0,
  blacks: 0,
  temperature: 0,
  tint: 0,
  saturation: 0,
  vibrance: 0,
};

const groups: { title: string; controls: { key: keyof Adjustments; label: string; min: number; max: number; step: number }[] }[] = [
  { title: "LIGHT", controls: [
    { key: "exposure", label: "Exposure", min: -5, max: 5, step: 0.01 },
    { key: "contrast", label: "Contrast", min: -100, max: 100, step: 1 },
    { key: "highlights", label: "Highlights", min: -100, max: 100, step: 1 },
    { key: "shadows", label: "Shadows", min: -100, max: 100, step: 1 },
    { key: "whites", label: "Whites", min: -100, max: 100, step: 1 },
    { key: "blacks", label: "Blacks", min: -100, max: 100, step: 1 },
  ]},
  { title: "COLOR", controls: [
    { key: "temperature", label: "Temperature", min: -100, max: 100, step: 1 },
    { key: "tint", label: "Tint", min: -100, max: 100, step: 1 },
    { key: "vibrance", label: "Vibrance", min: -100, max: 100, step: 1 },
    { key: "saturation", label: "Saturation", min: -100, max: 100, step: 1 },
  ]},
];

function formatValue(key: keyof Adjustments, value: number) {
  if (key === "exposure") return `${value > 0 ? "+" : ""}${value.toFixed(2)} EV`;
  return `${value > 0 ? "+" : ""}${Math.round(value)}`;
}

export default function App() {
  const [view, setView] = useState<View>("develop");
  const [file, setFile] = useState<File | null>(null);
  const [previewUrl, setPreviewUrl] = useState<string | null>(null);
  const [rawMetadata, setRawMetadata] = useState<RawFileMetadata | null>(null);
  const [histogram, setHistogram] = useState<number[]>([]);
  const [previewError, setPreviewError] = useState<string | null>(null);
  const [zoom, setZoom] = useState(1);
  const [compareMode, setCompareMode] = useState(false);
  const [adjustments, setAdjustments] = useState(initialAdjustments);
  const [expanded, setExpanded] = useState(["LIGHT", "COLOR"]);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!file || !isRasterFile(file.name)) {
      setPreviewUrl(null);
      return;
    }
    const url = URL.createObjectURL(file);
    setPreviewUrl(url);
    return () => URL.revokeObjectURL(url);
  }, [file]);

  const hasPreview = Boolean(previewUrl) || Boolean(file && isRawFile(file.name));

  useEffect(() => {
    let cancelled = false;
    setRawMetadata(null);
    if (!file || !isRawFile(file.name)) return;
    void file.arrayBuffer().then((buffer) =>
      invoke<RawFileMetadata>("read_raw_metadata", { bytes: Array.from(new Uint8Array(buffer)) })
    ).then((metadata) => { if (!cancelled) setRawMetadata(metadata); })
      .catch((error) => console.error("MotionPro RAW metadata failed", error));
    return () => { cancelled = true; };
  }, [file]);

  const fileSize = useMemo(() => {
    if (!file) return "";
    return file.size >= 1024 * 1024
      ? `${(file.size / (1024 * 1024)).toFixed(1)} MB`
      : `${Math.max(1, Math.round(file.size / 1024))} KB`;
  }, [file]);

  function chooseFile(next: File | undefined) {
    if (!next) return;
    setFile(next);
    setZoom(1);
    setCompareMode(false);
    setView("develop");
  }

  function update(key: keyof Adjustments, value: number) {
    setAdjustments((current) => ({ ...current, [key]: value }));
  }

  function toggleGroup(title: string) {
    setExpanded((current) => current.includes(title)
      ? current.filter((item) => item !== title)
      : [...current, title]);
  }

  function resetGroup(group: (typeof groups)[number]) {
    setAdjustments((current) => ({
      ...current,
      ...Object.fromEntries(group.controls.map((control) => [control.key, initialAdjustments[control.key]])),
    }));
  }

  return (
    <main className="app-shell">
      <header className="topbar">
        <div className="brand"><span className="brand-mark">M</span><span>motion<span className="brand-light">pro</span></span></div>
        <nav className="main-nav" aria-label="Main navigation">
          <button className={view === "library" ? "nav-item active" : "nav-item"} onClick={() => setView("library")}>Library</button>
          <button className={view === "develop" ? "nav-item active" : "nav-item"} onClick={() => setView("develop")}>Develop</button>
        </nav>
        <div className="top-actions">
          <span className="prototype-label">LIVE PREVIEW</span>
          <button className="quiet-button" onClick={() => setAdjustments(initialAdjustments)}>Reset edits</button>
          <button className="primary-button" onClick={() => inputRef.current?.click()}>＋ Import photo</button>
          <input ref={inputRef} className="visually-hidden" type="file" accept=".jpg,.jpeg,.png,.webp,.bmp,.tif,.tiff,.raw,.arw,.cr2,.cr3,.nef,.nrw,.raf,.rw2,.orf,.dng,.pef,.srw" onChange={(event) => chooseFile(event.target.files?.[0])} />
        </div>
      </header>

      <div className="workspace">
        <aside className="left-rail">
          <button className={view === "library" ? "rail-button selected" : "rail-button"} aria-label="Photos" title="Photos" onClick={() => setView("library")}>▧</button>
          <button className="rail-button" aria-label="Albums" title="Albums — not implemented yet" disabled>▤</button>
          <button className="rail-button" aria-label="Folders" title="Folders — not implemented yet" disabled>▱</button>
          <div className="rail-spacer" />
          <button className="rail-button" aria-label="Settings" title="Settings — not implemented yet" disabled>⚙</button>
        </aside>

        {view === "library" ? (
          <section className="library-view">
            <div className="section-heading">
              <div><p className="eyebrow">YOUR WORKSPACE</p><h1>Library</h1><p className="muted">A focused home for your photography.</p></div>
              <button className="primary-button" onClick={() => inputRef.current?.click()}>＋ Import photos</button>
            </div>
            {file ? (
              <button className="library-file" onClick={() => setView("develop")}>
                <span className="file-thumb">{previewUrl ? <img src={previewUrl} alt="" /> : "RAW"}</span>
                <span><strong>{file.name}</strong><small>{fileSize} · Recently imported</small></span>
                <span className="file-open">Open →</span>
              </button>
            ) : (
              <button className="empty-library" onClick={() => inputRef.current?.click()}>
                <span className="empty-icon">＋</span><strong>Bring your photos into MotionPro</strong>
                <span>Choose an image to start building your library.</span>
              </button>
            )}
          </section>
        ) : (
          <>
            <section className="editor-column">
              <div className="editor-toolbar">
                <div className="breadcrumbs"><span>Library</span><span className="crumb-separator">/</span><strong>{file?.name ?? "Untitled session"}</strong></div>
                <div className="canvas-actions"><button className="zoom-label zoom-fit" onClick={() => setZoom(1)} title="Fit image to window">FIT · {Math.round(zoom * 100)}%</button><button className="icon-button" aria-label="Zoom out" title="Zoom out" disabled={zoom <= 0.5} onClick={() => setZoom((value) => Math.max(0.5, Math.round((value - 0.25) * 100) / 100))}>−</button><button className="icon-button" aria-label="Zoom in" title="Zoom in" disabled={zoom >= 3} onClick={() => setZoom((value) => Math.min(3, Math.round((value + 0.25) * 100) / 100))}>＋</button><span className="toolbar-divider" /><button className="icon-button" aria-label="Compare before and after" aria-pressed={compareMode} title="Toggle before / after" onClick={() => setCompareMode((value) => !value)}>◫</button></div>
              </div>
              <div className="canvas-area">
                {hasPreview ? (
                  <div className="image-stage">{file && <RenderedPreview file={file} alt={file.name} adjustments={compareMode ? initialAdjustments : adjustments} zoom={zoom} onHistogram={setHistogram} onError={setPreviewError} />}</div>
                ) : (
                  <button className="canvas-empty" onClick={() => inputRef.current?.click()}>
                    <span className="canvas-glyph">◈</span>
                    <strong>{file ? "RAW preview could not be rendered" : "Your next great image starts here"}</strong>
                    <span>{file ? "MotionPro could not develop this RAW file. Check that the camera format is supported." : "Import a photo to begin. JPG, PNG, WebP, BMP, TIFF and supported camera RAW files are rendered by the native engine."}</span>
                    <span className="canvas-cta">＋ Choose a photo</span>
                  </button>
                )}
                {previewError && <div className="preview-error" role="alert"><strong>Preview unavailable</strong><span>{previewError}</span></div>}
                <div className="canvas-footer"><span>{file ? file.name : "NO IMAGE SELECTED"}</span><span>{previewError ? "RENDER FAILED" : hasPreview ? "LIVE RENDER · PREVIEW RESOLUTION" : "PREVIEW NOT RENDERED"}</span></div>
              </div>
              <div className="filmstrip">
                <div className="filmstrip-heading"><span>FILMSTRIP</span><span>{file ? "1 PHOTO" : "0 PHOTOS"}</span></div>
                {file ? <button className="film-item active" onClick={() => setView("develop")}><span className="film-thumb">{previewUrl ? <img src={previewUrl} alt="" /> : "RAW"}</span><small>{file.name}</small></button> : <div className="film-empty">Imported photos will appear here.</div>}
              </div>
            </section>

            <aside className="adjustments-panel">
              <div className="panel-heading"><div><p className="eyebrow">IMAGE CONTROLS</p><h2>Develop</h2></div><button className="icon-button" onClick={() => setAdjustments(initialAdjustments)} aria-label="Reset adjustments">↺</button></div>
              {rawMetadata && <div className="metadata-card">
                <div className="histogram-top"><span>CAMERA</span><span>{rawMetadata.make} {rawMetadata.model}</span></div>
                <div className="metadata-line"><span>Lens</span><span>{rawMetadata.lens ?? "—"}</span></div>
                <div className="metadata-line"><span>ISO</span><span>{rawMetadata.iso ?? "—"}</span></div>
                <div className="metadata-line"><span>Captured</span><span>{rawMetadata.capturedAt ?? "—"}</span></div>
              </div>}
              <div className="histogram-card"><div className="histogram-top"><span>HISTOGRAM</span><span className="muted">—</span></div>{histogram.length ? <div className="histogram-bars" aria-label="Live luminance histogram">{histogram.map((height,index)=><span key={index} style={{height: String(height)+"%"}} />)}</div> : <div className="histogram-empty">Histogram appears after rendering</div>}</div>
              {groups.map((group) => (
                <section className="control-group" key={group.title}>
                  <div className="group-header-row">
                    <button className="group-heading" onClick={() => toggleGroup(group.title)} aria-expanded={expanded.includes(group.title)}>
                      <span>{group.title}</span><span>{expanded.includes(group.title) ? "−" : "+"}</span>
                    </button>
                    <button className="group-reset" onClick={() => resetGroup(group)} title={`Reset ${group.title.toLowerCase()} controls`} aria-label={`Reset ${group.title.toLowerCase()} controls`}>↺</button>
                  </div>
                  {expanded.includes(group.title) && group.controls.map((control) => (
                    <Slider
                      key={control.key}
                      label={control.label}
                      min={control.min}
                      max={control.max}
                      step={control.step}
                      value={adjustments[control.key]}
                      defaultValue={0}
                      formatValue={(value) => formatValue(control.key, value)}
                      onChange={(value) => update(control.key, value)}
                    />
                  ))}
                </section>
              ))}
              <div className="engine-note"><span className="status-dot" /> RapidRAW GPU processing · canvas preview</div>
            </aside>
          </>
        )}
      </div>
      <footer className="statusbar"><span><i className="status-dot" /> MotionPro workspace</span><span>{file ? file.name : "Ready for import"}</span><span>ENGINE: RAPIDRAW GPU PIPELINE · IPC CANVAS PREVIEW</span></footer>
    </main>
  );
}
