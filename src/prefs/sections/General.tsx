import { useEffect, useState } from "react";
import { api, Theme } from "../../api";
import { SectionProps } from "../PrefsApp";
import { HotkeyInput, Row, Toggle } from "../shared";

export default function General({ settings, update }: SectionProps) {
  const [themes, setThemes] = useState<Theme[]>([]);

  useEffect(() => {
    api.listThemes().then(setThemes).catch(() => {});
  }, []);

  return (
    <div>
      <h1>General</h1>
      <div className="section-desc">Core behaviour of the AlfredW launcher.</div>

      <div className="prefs-group">
        <Row label="AlfredW Hotkey" hint="Summons or dismisses the launcher from anywhere">
          <HotkeyInput value={settings.hotkey} onChange={(hotkey) => update({ hotkey })} />
        </Row>
        <Row label="Launch at login" hint="Start AlfredW automatically when you log in">
          <Toggle
            on={settings.launchAtLogin}
            onChange={(launchAtLogin) => update({ launchAtLogin })}
          />
        </Row>
        <Row label="Maximum results" hint="How many rows the launcher shows at most">
          <input
            type="number"
            min={5}
            max={100}
            value={settings.maxResults}
            onChange={(e) => update({ maxResults: parseInt(e.target.value || "40", 10) })}
            style={{ width: 70 }}
          />
        </Row>
        <Row label="Theme">
          <select value={settings.theme} onChange={(e) => update({ theme: e.target.value })}>
            {themes.map((t) => (
              <option key={t.id} value={t.id}>
                {t.name}
              </option>
            ))}
          </select>
        </Row>
      </div>
    </div>
  );
}
