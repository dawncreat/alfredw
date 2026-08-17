import { useEffect, useState } from "react";
import { api, Snippet } from "../../api";
import { SectionProps } from "../PrefsApp";
import { Row, Toggle } from "../shared";

const EMPTY: Snippet = {
  id: "",
  collection: "Default",
  name: "",
  keyword: "",
  content: "",
  autoExpand: false,
};

export default function SnippetsPrefs({ settings, update }: SectionProps) {
  const [snippets, setSnippets] = useState<Snippet[]>([]);
  const [editing, setEditing] = useState<Snippet | null>(null);

  const refresh = () => api.snippetsList().then(setSnippets).catch(() => {});
  useEffect(() => {
    refresh();
  }, []);

  const save = async () => {
    if (!editing || !editing.name.trim()) return;
    const snippet = { ...editing, id: editing.id || crypto.randomUUID() };
    await api.snippetSave(snippet);
    setEditing(null);
    refresh();
  };

  const collections = [...new Set(snippets.map((s) => s.collection))];

  return (
    <div>
      <h1>Snippets</h1>
      <div className="section-desc">
        Paste from the launcher (type <b>snip</b>) or auto-expand keywords as you type anywhere
        (Windows). Placeholders: {"{date} {time} {datetime} {clipboard} {cursor}"}.
      </div>

      <div className="prefs-group">
        <Row
          label="Auto-expansion"
          hint="Replace snippet keywords as you type in any application (Windows only)"
        >
          <Toggle
            on={settings.snippetExpansion}
            onChange={(snippetExpansion) => update({ snippetExpansion })}
          />
        </Row>
      </div>

      {collections.map((collection) => (
        <div className="prefs-group" key={collection}>
          <Row label={collection} hint={`${snippets.filter((s) => s.collection === collection).length} snippets`}>
            <span />
          </Row>
          {snippets
            .filter((s) => s.collection === collection)
            .map((snippet) => (
              <Row
                key={snippet.id}
                label={`${snippet.name}${snippet.keyword ? ` — ${snippet.keyword}` : ""}`}
                hint={snippet.content.slice(0, 80)}
              >
                <span style={{ display: "flex", gap: 6 }}>
                  <button onClick={() => setEditing(snippet)}>Edit</button>
                  <button
                    className="danger"
                    onClick={() => api.snippetDelete(snippet.id).then(refresh)}
                  >
                    Delete
                  </button>
                </span>
              </Row>
            ))}
        </div>
      ))}

      {!editing && (
        <button className="primary" onClick={() => setEditing({ ...EMPTY })}>
          New Snippet
        </button>
      )}

      {editing && (
        <div className="prefs-group" style={{ padding: 16 }}>
          <div style={{ display: "flex", gap: 8, marginBottom: 8, flexWrap: "wrap" }}>
            <input
              type="text"
              placeholder="Name"
              value={editing.name}
              onChange={(e) => setEditing({ ...editing, name: e.target.value })}
            />
            <input
              type="text"
              placeholder="Collection"
              value={editing.collection}
              onChange={(e) => setEditing({ ...editing, collection: e.target.value })}
            />
            <input
              type="text"
              placeholder="Keyword e.g. !sig"
              value={editing.keyword}
              onChange={(e) => setEditing({ ...editing, keyword: e.target.value })}
            />
            <label style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 12 }}>
              Auto-expand
              <Toggle
                on={editing.autoExpand}
                onChange={(autoExpand) => setEditing({ ...editing, autoExpand })}
              />
            </label>
          </div>
          <textarea
            placeholder="Snippet content... use {date}, {time}, {clipboard}, {cursor}"
            value={editing.content}
            onChange={(e) => setEditing({ ...editing, content: e.target.value })}
          />
          <div style={{ display: "flex", gap: 8, marginTop: 10 }}>
            <button className="primary" onClick={save}>
              Save Snippet
            </button>
            <button onClick={() => setEditing(null)}>Cancel</button>
          </div>
        </div>
      )}
    </div>
  );
}
