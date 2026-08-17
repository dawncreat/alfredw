import { useEffect, useRef, useState } from "react";
import { api, ClipRow } from "../api";

export default function ClipboardMode({
  filter,
  onDone,
}: {
  filter: string;
  onDone: () => void;
}) {
  const [clips, setClips] = useState<ClipRow[]>([]);
  const [sel, setSel] = useState(0);
  const [imageUrl, setImageUrl] = useState<string | null>(null);

  const refresh = () => api.clipHistory(filter).then(setClips).catch(() => {});

  useEffect(() => {
    refresh();
    setSel(0);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [filter]);

  const selected = clips[sel];

  // Image preview: raw RGBA from the backend rendered through a canvas.
  useEffect(() => {
    setImageUrl(null);
    if (!selected || selected.kind !== "image") return;
    let cancelled = false;
    api.clipImage(selected.id).then((img) => {
      if (cancelled || !img) return;
      const bin = atob(img.rgbaBase64);
      const bytes = new Uint8ClampedArray(bin.length);
      for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
      const canvas = document.createElement("canvas");
      canvas.width = img.width;
      canvas.height = img.height;
      const ctx = canvas.getContext("2d");
      if (!ctx) return;
      ctx.putImageData(new ImageData(bytes, img.width, img.height), 0, 0);
      setImageUrl(canvas.toDataURL());
    });
    return () => {
      cancelled = true;
    };
  }, [selected?.id, selected?.kind]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = e.metaKey || e.ctrlKey;
      if (e.key === "ArrowDown") {
        e.preventDefault();
        setSel((s) => Math.min(s + 1, clips.length - 1));
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        setSel((s) => Math.max(s - 1, 0));
      } else if (e.key === "Enter") {
        e.preventDefault();
        const clip = clips[sel];
        if (clip) {
          api.execute({ type: "paste_clip", clip_id: clip.id }, `clip:${clip.id}`, "clipboard");
          onDone();
        }
      } else if (mod && e.key.toLowerCase() === "p") {
        e.preventDefault();
        const clip = clips[sel];
        if (clip) api.clipTogglePin(clip.id).then(refresh);
      } else if (mod && e.key === "Backspace") {
        e.preventDefault();
        const clip = clips[sel];
        if (clip) {
          api.clipDelete(clip.id).then(refresh);
          setSel((s) => Math.max(0, s - 1));
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [clips, sel]);

  return (
    <>
      <div className="clip-split" style={{ flex: 1 }}>
        <div className="clip-list">
          {clips.length === 0 && <div className="empty-hint">No clipboard history yet</div>}
          {clips.map((clip, i) => (
            <ClipRowView key={clip.id} clip={clip} selected={i === sel} onHover={() => setSel(i)} />
          ))}
        </div>
        <div className="clip-preview">
          {selected?.kind === "image" ? (
            imageUrl ? (
              <img src={imageUrl} alt="clipboard" />
            ) : (
              "Loading image..."
            )
          ) : (
            selected?.text ?? ""
          )}
        </div>
      </div>
      <div className="footer-hints">
        <span>⏎ paste</span>
        <span>⌘P pin</span>
        <span>⌘⌫ delete</span>
        <span>esc back</span>
      </div>
    </>
  );
}

function ClipRowView({
  clip,
  selected,
  onHover,
}: {
  clip: ClipRow;
  selected: boolean;
  onHover: () => void;
}) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (selected) ref.current?.scrollIntoView({ block: "nearest" });
  }, [selected]);
  const icon = clip.kind === "image" ? "🖼️" : clip.kind === "file" ? "📄" : "📋";
  const when = new Date(clip.created * 1000).toLocaleString();
  return (
    <div
      ref={ref}
      className={`result-row${selected ? " selected" : ""}`}
      onMouseMove={onHover}
    >
      <div className="result-icon">{clip.pinned ? "📌" : icon}</div>
      <div className="result-text">
        <div className="result-title">{clip.preview || "(empty)"}</div>
        <div className="result-subtitle">{when}</div>
      </div>
    </div>
  );
}
