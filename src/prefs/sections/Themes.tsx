import { useEffect, useState } from "react";
import { open, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { api, Theme } from "../../api";
import { SectionProps } from "../PrefsApp";
import { Row } from "../shared";

const COLOR_LABELS: Record<string, string> = {
  "window-bg": "Window background",
  "input-text": "Input text",
  "input-placeholder": "Placeholder",
  "result-title": "Result title",
  "result-subtitle": "Result subtitle",
  "selection-bg": "Selection background",
  "selection-title": "Selected title",
  "selection-subtitle": "Selected subtitle",
  accent: "Accent",
  border: "Border",
  hint: "Hints",
};

export default function Themes({ settings, update }: SectionProps) {
  const [themes, setThemes] = useState<Theme[]>([]);
  const [editing, setEditing] = useState<Theme | null>(null);

  const refresh = () => api.listThemes().then(setThemes).catch(() => {});
  useEffect(() => {
    refresh();
  }, []);

  const duplicate = (theme: Theme) => {
    setEditing({
      ...structuredClone(theme),
      id: `custom-${Date.now()}`,
      name: `${theme.name} Copy`,
      builtin: false,
    });
  };

  const saveEditing = async () => {
    if (!editing) return;
    await api.saveTheme(editing);
    await refresh();
    setEditing(null);
  };

  const importTheme = async () => {
    const file = await open({ filters: [{ name: "Theme", extensions: ["json"] }] });
    if (typeof file !== "string") return;
    await api.themeImport(file);
    await refresh();
  };

  const exportTheme = async (theme: Theme) => {
    const dest = await saveDialog({
      defaultPath: `${theme.id}.json`,
      filters: [{ name: "Theme", extensions: ["json"] }],
    });
    if (dest) await api.themeExport(theme.id, dest);
  };

  return (
    <div>
      <h1>Appearance</h1>
      <div className="section-desc">
        Pick a theme for the launcher, or duplicate one and make it yours.
      </div>

      <div className="prefs-group">
        {themes.map((theme) => (
          <Row
            key={theme.id}
            label={`${theme.name}${theme.builtin ? " (built-in)" : ""}`}
            hint={theme.id === settings.theme ? "Active" : undefined}
          >
            <span style={{ display: "flex", gap: 6 }}>
              {theme.id !== settings.theme && (
                <button className="primary" onClick={() => update({ theme: theme.id })}>
                  Use
                </button>
              )}
              <button onClick={() => duplicate(theme)}>Duplicate</button>
              <button onClick={() => exportTheme(theme)}>Export</button>
              {!theme.builtin && (
                <>
                  <button onClick={() => setEditing(structuredClone(theme))}>Edit</button>
                  <button
                    className="danger"
                    onClick={() => api.deleteTheme(theme.id).then(refresh)}
                  >
                    Delete
                  </button>
                </>
              )}
            </span>
          </Row>
        ))}
        <Row label="Import theme" hint="Load a theme .json exported from AlfredW">
          <button onClick={importTheme}>Import...</button>
        </Row>
      </div>

      {editing && (
        <div className="prefs-group" style={{ padding: 16 }}>
          <ThemePreview theme={editing} />
          <div style={{ display: "flex", gap: 8, marginBottom: 12, flexWrap: "wrap" }}>
            <input
              type="text"
              value={editing.name}
              onChange={(e) => setEditing({ ...editing, name: e.target.value })}
            />
            <input
              type="text"
              value={editing.fontFamily}
              style={{ flex: 1, minWidth: 200 }}
              onChange={(e) => setEditing({ ...editing, fontFamily: e.target.value })}
            />
            <label style={{ fontSize: 11 }}>
              Radius{" "}
              <input
                type="number"
                style={{ width: 55 }}
                value={editing.radius}
                onChange={(e) => setEditing({ ...editing, radius: +e.target.value })}
              />
            </label>
            <label style={{ fontSize: 11 }}>
              Opacity{" "}
              <input
                type="number"
                step={0.01}
                min={0.3}
                max={1}
                style={{ width: 60 }}
                value={editing.opacity}
                onChange={(e) => setEditing({ ...editing, opacity: +e.target.value })}
              />
            </label>
            <label style={{ fontSize: 11 }}>
              Blur{" "}
              <input
                type="number"
                style={{ width: 55 }}
                value={editing.blur}
                onChange={(e) => setEditing({ ...editing, blur: +e.target.value })}
              />
            </label>
          </div>
          <div className="color-grid">
            {Object.entries(editing.colors).map(([key, value]) => (
              <div className="color-cell" key={key}>
                <input
                  type="color"
                  value={value}
                  onChange={(e) =>
                    setEditing({
                      ...editing,
                      colors: { ...editing.colors, [key]: e.target.value },
                    })
                  }
                />
                {COLOR_LABELS[key] ?? key}
              </div>
            ))}
          </div>
          <div style={{ display: "flex", gap: 8, marginTop: 12 }}>
            <button className="primary" onClick={saveEditing}>
              Save Theme
            </button>
            <button onClick={() => setEditing(null)}>Cancel</button>
          </div>
        </div>
      )}
    </div>
  );
}

function ThemePreview({ theme }: { theme: Theme }) {
  const c = theme.colors;
  return (
    <div
      className="theme-preview"
      style={{
        background: c["window-bg"],
        borderRadius: theme.radius,
        fontFamily: theme.fontFamily,
      }}
    >
      <div style={{ color: c["input-text"], fontSize: 22, fontWeight: 300, marginBottom: 10 }}>
        alfredw preview
      </div>
      <div
        style={{
          background: c["selection-bg"],
          borderRadius: 6,
          padding: "6px 10px",
          marginBottom: 4,
        }}
      >
        <div style={{ color: c["selection-title"], fontSize: theme.titleFontSize }}>
          Selected result
        </div>
        <div style={{ color: c["selection-subtitle"], fontSize: theme.subtitleFontSize }}>
          Selected subtitle
        </div>
      </div>
      <div style={{ padding: "6px 10px" }}>
        <div style={{ color: c["result-title"], fontSize: theme.titleFontSize }}>
          Another result
        </div>
        <div style={{ color: c["result-subtitle"], fontSize: theme.subtitleFontSize }}>
          Subtitle text
        </div>
      </div>
    </div>
  );
}
