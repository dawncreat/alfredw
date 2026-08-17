import { useEffect, useMemo, useRef, useState } from "react";
import { api, Snippet } from "../api";

export default function SnippetsMode({
  filter,
  onDone,
}: {
  filter: string;
  onDone: () => void;
}) {
  const [snippets, setSnippets] = useState<Snippet[]>([]);
  const [sel, setSel] = useState(0);

  useEffect(() => {
    api.snippetsList().then(setSnippets).catch(() => {});
  }, []);

  const visible = useMemo(() => {
    const f = filter.trim().toLowerCase();
    if (!f) return snippets;
    return snippets.filter(
      (s) =>
        s.name.toLowerCase().includes(f) ||
        s.keyword.toLowerCase().includes(f) ||
        s.content.toLowerCase().includes(f) ||
        s.collection.toLowerCase().includes(f),
    );
  }, [snippets, filter]);

  useEffect(() => setSel(0), [filter]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = e.metaKey || e.ctrlKey;
      if (e.key === "ArrowDown") {
        e.preventDefault();
        setSel((s) => Math.min(s + 1, visible.length - 1));
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        setSel((s) => Math.max(s - 1, 0));
      } else if (e.key === "Enter") {
        e.preventDefault();
        const snippet = visible[sel];
        if (snippet) {
          api.pasteSnippet(snippet.id);
          onDone();
        }
      } else if (mod && e.key.toLowerCase() === "c") {
        e.preventDefault();
        const snippet = visible[sel];
        if (snippet) {
          api.execute({ type: "copy_text", text: snippet.content });
          onDone();
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [visible, sel]);

  return (
    <>
      <div className="results" style={{ flex: 1 }}>
        {visible.length === 0 && (
          <div className="empty-hint">No snippets — add some in Preferences → Snippets</div>
        )}
        {visible.map((snippet, i) => (
          <SnippetRow
            key={snippet.id}
            snippet={snippet}
            selected={i === sel}
            onHover={() => setSel(i)}
          />
        ))}
      </div>
      <div className="footer-hints">
        <span>⏎ paste</span>
        <span>⌘C copy</span>
        <span>esc back</span>
      </div>
    </>
  );
}

function SnippetRow({
  snippet,
  selected,
  onHover,
}: {
  snippet: Snippet;
  selected: boolean;
  onHover: () => void;
}) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (selected) ref.current?.scrollIntoView({ block: "nearest" });
  }, [selected]);
  return (
    <div ref={ref} className={`result-row${selected ? " selected" : ""}`} onMouseMove={onHover}>
      <div className="result-icon">✂️</div>
      <div className="result-text">
        <div className="result-title">
          {snippet.name}
          {snippet.keyword ? `  ·  ${snippet.keyword}` : ""}
        </div>
        <div className="result-subtitle">
          {snippet.collection} — {snippet.content.slice(0, 90)}
        </div>
      </div>
    </div>
  );
}
