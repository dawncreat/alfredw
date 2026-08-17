import { api } from "../../api";
import { SectionProps } from "../PrefsApp";
import { HotkeyInput, Row, Toggle } from "../shared";

export default function ClipboardPrefs({ settings, update }: SectionProps) {
  return (
    <div>
      <h1>Clipboard History</h1>
      <div className="section-desc">
        Everything you copy is kept searchable. Open the viewer with its hotkey or by typing{" "}
        <b>clip</b> in the launcher.
      </div>

      <div className="prefs-group">
        <Row label="Clipboard history" hint="Record text, images and file paths you copy">
          <Toggle
            on={settings.clipboardEnabled}
            onChange={(clipboardEnabled) => update({ clipboardEnabled })}
          />
        </Row>
        <Row label="Viewer hotkey">
          <HotkeyInput
            value={settings.clipboardHotkey}
            onChange={(clipboardHotkey) => update({ clipboardHotkey })}
          />
        </Row>
        <Row label="Keep history for" hint="Older unpinned entries are deleted automatically">
          <select
            value={settings.clipboardRetentionDays}
            onChange={(e) => update({ clipboardRetentionDays: parseInt(e.target.value, 10) })}
          >
            <option value={1}>24 hours</option>
            <option value={7}>7 days</option>
            <option value={30}>1 month</option>
            <option value={90}>3 months</option>
            <option value={365}>1 year</option>
          </select>
        </Row>
        <Row label="Clear history" hint="Removes all unpinned entries now">
          <button className="danger" onClick={() => api.clipClear()}>
            Clear Now
          </button>
        </Row>
      </div>
    </div>
  );
}
