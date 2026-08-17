import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api, iconFor, ResultItem } from "../api";
import { applyTheme } from "../theme";
import ClipboardMode from "./ClipboardMode";
import SnippetsMode from "./SnippetsMode";

type Mode = "search" | "clipboard" | "snippets";

export default function SearchApp() {
  const [mode, setMode] = useState<Mode>("search");
  const [query, setQuery] = useState("");
  const [items, setItems] = useState<ResultItem[]>([]);
  const [sel, setSel] = useState(0);
  const [actionItems, setActionItems] = useState<ResultItem[] | null>(null);
  const [largeType, setLargeType] = useState<string | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const seqRef = useRef(0);
  const queryRef = useRef("");
  queryRef.current = query;

  const reset = useCallback(() => {
    setMode("search");
    setQuery("");
    setItems([]);
    setSel(0);
    setActionItems(null);
    setLargeType(null);
    requestAnimationFrame(() => inputRef.current?.focus());
  }, []);

  // Theme + backend events
  useEffect(() => {
    api.getActiveTheme().then(applyTheme).catch(() => {});
    const subs = [
      listen("window-shown", () => reset()),
      listen<string>("set-mode", (e) => {
        setMode(e.payload as Mode);
        setQuery("");
        setSel(0);
        setActionItems(null);
        requestAnimationFrame(() => inputRef.current?.focus());
      }),
      listen<string>("large-type", (e) => setLargeType(e.payload)),
      listen("settings-changed", () => api.getActiveTheme().then(applyTheme).catch(() => {})),
      listen("theme-changed", () => api.getActiveTheme().then(applyTheme).catch(() => {})),
    ];
    return () => {
      subs.forEach((p) => p.then((un) => un()));
    };
  }, [reset]);

  // Query the router whenever input changes (search mode only).
  useEffect(() => {
    if (mode !== "search") return;
    const seq = ++seqRef.current;
    api
      .query(query)
      .then((results) => {
        if (seq === seqRef.current) {
          setItems(results);
          setSel(0);
        }
      })
      .catch(() => {});
  }, [query, mode]);

  const hide = useCallback(() => {
    api.hideWindow();
    reset();
  }, [reset]);

  const run = useCallback(
    async (item: ResultItem) => {
      const action = item.action;
      switch (action.type) {
        case "browse": {
          const sep = action.path.includes("\\") ? "\\" : "/";
          setActionItems(null);
          setQuery(action.path.endsWith(sep) ? action.path : action.path + sep);
          inputRef.current?.focus();
          return;
        }
        case "show_mode":
          setMode(action.mode as Mode);
          setQuery("");
          setSel(0);
          return;
        case "nothing":
          if (item.autocomplete) setQuery(item.autocomplete);
          return;
        case "large_type":
          setLargeType(action.text);
          setActionItems(null);
          return;
        default:
          try {
            await api.execute(action, item.id, item.category);
          } catch (e) {
            console.error(e);
          }
          hide();
      }
    },
    [hide],
  );

  const openFileActions = useCallback(async (item: ResultItem) => {
    const path =
      item.action.type === "open_path" || item.action.type === "reveal_path"
        ? item.action.path
        : item.action.type === "browse"
          ? item.action.path
          : null;
    if (!path) return;
    const actions = await api.fileActions(path);
    setActionItems(actions);
    setSel(0);
  }, []);

  const visible = actionItems ?? items;

  const onKeyDown = useCallback(
    (e: React.KeyboardEvent) => {
      const mod = e.metaKey || e.ctrlKey;
      if (largeType !== null) {
        if (e.key === "Escape" || e.key === "Enter") {
          e.preventDefault();
          setLargeType(null);
        }
        return;
      }
      if (e.key === "Escape") {
        e.preventDefault();
        if (actionItems) setActionItems(null);
        else if (mode !== "search") {
          setMode("search");
          setQuery("");
        } else hide();
        return;
      }
      if (mode !== "search") return; // modes handle their own keys

      if (e.key === "ArrowDown") {
        e.preventDefault();
        setSel((s) => Math.min(s + 1, visible.length - 1));
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        setSel((s) => Math.max(s - 1, 0));
      } else if (e.key === "Tab") {
        e.preventDefault();
        const item = visible[sel];
        if (item?.autocomplete) setQuery(item.autocomplete);
      } else if (e.key === "Enter") {
        e.preventDefault();
        const item = visible[sel];
        if (item) run(item);
      } else if (e.key === "ArrowRight" && !actionItems) {
        const item = visible[sel];
        if (
          item &&
          (item.category === "file" || item.category === "folder") &&
          inputRef.current &&
          inputRef.current.selectionStart === query.length
        ) {
          e.preventDefault();
          openFileActions(item);
        }
      } else if (mod && e.key >= "1" && e.key <= "9") {
        e.preventDefault();
        const item = visible[parseInt(e.key, 10) - 1];
        if (item) run(item);
      } else if (mod && e.key.toLowerCase() === "l") {
        e.preventDefault();
        const item = visible[sel];
        if (item) setLargeType(item.title);
      } else if (mod && e.key === ",") {
        e.preventDefault();
        api.openPreferences();
        hide();
      }
    },
    [visible, sel, run, hide, mode, actionItems, largeType, query, openFileActions],
  );

  const placeholder =
    mode === "clipboard"
      ? "Search clipboard history..."
      : mode === "snippets"
        ? "Search snippets..."
        : "AlfredW Search";

  return (
    <div className="launcher" onKeyDown={onKeyDown}>
      <div className="query-row">
        {mode !== "search" && (
          <span className="mode-badge">{mode === "clipboard" ? "Clipboard" : "Snippets"}</span>
        )}
        {actionItems && <span className="mode-badge">Actions</span>}
        <input
          ref={inputRef}
          className="query-input"
          value={query}
          placeholder={placeholder}
          onChange={(e) => {
            setQuery(e.target.value);
            setActionItems(null);
          }}
          autoFocus
          spellCheck={false}
        />
      </div>

      {mode === "search" && visible.length > 0 && (
        <div className="results">
          {visible.map((item, i) => (
            <ResultRow
              key={item.id}
              item={item}
              selected={i === sel}
              index={i}
              onHover={() => setSel(i)}
              onClick={() => run(item)}
            />
          ))}
        </div>
      )}

      {mode === "search" && query.trim() === "" && visible.length === 0 && (
        <div className="empty-hint">
          Type to search apps, files and more · <b>=</b> calculator · <b>&gt;</b> terminal ·{" "}
          <b>/</b> browse · <b>clip</b> clipboard · <b>snip</b> snippets
        </div>
      )}

      {mode === "clipboard" && (
        <ClipboardMode filter={query} onDone={hide} />
      )}
      {mode === "snippets" && (
        <SnippetsMode filter={query} onDone={hide} />
      )}

      {mode === "search" && (
        <div className="footer-hints">
          <span>⏎ open</span>
          <span>⇥ complete</span>
          <span>→ actions</span>
          <span>⌘L large type</span>
          <span>esc close</span>
        </div>
      )}

      {largeType !== null && (
        <div className="large-type-overlay" onClick={() => setLargeType(null)}>
          <div className="large-type-text" style={{ fontSize: fitFontSize(largeType) }}>
            {largeType}
          </div>
        </div>
      )}
    </div>
  );
}

function fitFontSize(text: string): number {
  if (text.length < 12) return 72;
  if (text.length < 32) return 48;
  if (text.length < 80) return 32;
  return 20;
}

function ResultRow({
  item,
  selected,
  index,
  onHover,
  onClick,
}: {
  item: ResultItem;
  selected: boolean;
  index: number;
  onHover: () => void;
  onClick: () => void;
}) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (selected) ref.current?.scrollIntoView({ block: "nearest" });
  }, [selected]);
  return (
    <div
      ref={ref}
      className={`result-row${selected ? " selected" : ""}`}
      onMouseMove={onHover}
      onClick={onClick}
    >
      <div className="result-icon">{iconFor(item)}</div>
      <div className="result-text">
        <div className="result-title">{item.title}</div>
        <div className="result-subtitle">{item.subtitle}</div>
      </div>
      {index < 9 && <div className="result-shortcut">⌘{index + 1}</div>}
    </div>
  );
}
