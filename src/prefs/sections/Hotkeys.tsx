import { useEffect, useState } from "react";
import { api, Workflow } from "../../api";
import { SectionProps } from "../PrefsApp";
import { HotkeyInput, Row } from "../shared";

export default function Hotkeys({ settings, update }: SectionProps) {
  const [workflows, setWorkflows] = useState<Workflow[]>([]);

  useEffect(() => {
    api.workflowsList().then(setWorkflows).catch(() => {});
  }, []);

  const actionOptions: [string, string][] = [
    ["mode:clipboard", "Open Clipboard History"],
    ["mode:snippets", "Open Snippet Viewer"],
    ...workflows.flatMap((wf) =>
      wf.nodes
        .filter((n) => n.kind.startsWith("input.") || n.kind === "trigger.hotkey")
        .map(
          (n) =>
            [`workflow:${wf.id}:${n.id}`, `Workflow: ${wf.name} (${n.kind.split(".")[1]})`] as [
              string,
              string,
            ],
        ),
    ),
  ];

  const patch = (id: string, changes: Partial<{ hotkey: string; action: string }>) => {
    update({
      customHotkeys: settings.customHotkeys.map((h) => (h.id === id ? { ...h, ...changes } : h)),
    });
  };

  return (
    <div>
      <h1>Hotkeys</h1>
      <div className="section-desc">Global shortcuts that work from any application.</div>

      <div className="prefs-group">
        <Row label="Summon AlfredW">
          <HotkeyInput value={settings.hotkey} onChange={(hotkey) => update({ hotkey })} />
        </Row>
        <Row label="Clipboard history">
          <HotkeyInput
            value={settings.clipboardHotkey}
            onChange={(clipboardHotkey) => update({ clipboardHotkey })}
          />
        </Row>
      </div>

      <div className="prefs-group">
        <Row label="Custom hotkeys" hint="Bind any workflow or viewer to a global shortcut">
          <button
            className="primary"
            onClick={() =>
              update({
                customHotkeys: [
                  ...settings.customHotkeys,
                  { id: crypto.randomUUID(), hotkey: "", action: "mode:clipboard" },
                ],
              })
            }
          >
            Add Hotkey
          </button>
        </Row>
        {settings.customHotkeys.map((custom) => (
          <Row key={custom.id} label="">
            <span style={{ display: "flex", gap: 8, width: "100%", justifyContent: "flex-end" }}>
              <HotkeyInput
                value={custom.hotkey}
                onChange={(hotkey) => patch(custom.id, { hotkey })}
              />
              <select
                value={custom.action}
                onChange={(e) => patch(custom.id, { action: e.target.value })}
                style={{ maxWidth: 280 }}
              >
                {actionOptions.map(([value, label]) => (
                  <option key={value} value={value}>
                    {label}
                  </option>
                ))}
              </select>
              <button
                className="danger"
                onClick={() =>
                  update({
                    customHotkeys: settings.customHotkeys.filter((h) => h.id !== custom.id),
                  })
                }
              >
                ✕
              </button>
            </span>
          </Row>
        ))}
      </div>
    </div>
  );
}
