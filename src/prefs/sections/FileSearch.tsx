import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { api, IndexStatus } from "../../api";
import { SectionProps } from "../PrefsApp";
import { Row } from "../shared";

export default function FileSearch({ settings, update }: SectionProps) {
  const [status, setStatus] = useState<IndexStatus | null>(null);
  const [newExclude, setNewExclude] = useState("");

  const refresh = () => api.indexStatus().then(setStatus).catch(() => {});
  useEffect(() => {
    refresh();
    const timer = setInterval(refresh, 3000);
    return () => clearInterval(timer);
  }, []);

  const addScope = async () => {
    const dir = await open({ directory: true, multiple: false });
    if (typeof dir === "string" && !settings.searchScopes.includes(dir)) {
      update({ searchScopes: [...settings.searchScopes, dir] });
    }
  };

  return (
    <div>
      <h1>File Search</h1>
      <div className="section-desc">
        AlfredW keeps its own index of these folders. Keywords: <b>open</b> (search files),{" "}
        <b>find</b> (reveal), <b>in</b> (search file contents), or start with <b>/</b> or <b>~</b>{" "}
        to navigate the filesystem.
      </div>

      <div className="prefs-group">
        <Row
          label="Index status"
          hint={
            status
              ? `${status.apps} apps · ${status.files.toLocaleString()} files${status.building ? " · building..." : ""}`
              : "..."
          }
        >
          <button onClick={() => api.rebuildIndexes().then(refresh)}>Rebuild Now</button>
        </Row>
      </div>

      <div className="prefs-group">
        <Row label="Search scopes" hint="Folders included in the file index">
          <button onClick={addScope}>Add Folder...</button>
        </Row>
        {settings.searchScopes.map((scope) => (
          <Row key={scope} label={scope}>
            <button
              className="danger"
              onClick={() =>
                update({ searchScopes: settings.searchScopes.filter((s) => s !== scope) })
              }
            >
              Remove
            </button>
          </Row>
        ))}
      </div>

      <div className="prefs-group">
        <Row label="Excluded names" hint="Folder names skipped while indexing">
          <span style={{ display: "flex", gap: 8 }}>
            <input
              type="text"
              value={newExclude}
              placeholder="node_modules"
              onChange={(e) => setNewExclude(e.target.value)}
            />
            <button
              onClick={() => {
                const v = newExclude.trim();
                if (v && !settings.indexExclude.includes(v)) {
                  update({ indexExclude: [...settings.indexExclude, v] });
                  setNewExclude("");
                }
              }}
            >
              Add
            </button>
          </span>
        </Row>
        {settings.indexExclude.map((name) => (
          <Row key={name} label={name}>
            <button
              className="danger"
              onClick={() =>
                update({ indexExclude: settings.indexExclude.filter((n) => n !== name) })
              }
            >
              Remove
            </button>
          </Row>
        ))}
      </div>
    </div>
  );
}
