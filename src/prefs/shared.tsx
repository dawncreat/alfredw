import { useState } from "react";

export function Toggle({ on, onChange }: { on: boolean; onChange: (v: boolean) => void }) {
  return <div className={`toggle${on ? " on" : ""}`} onClick={() => onChange(!on)} />;
}

export function Row({
  label,
  hint,
  children,
}: {
  label: string;
  hint?: string;
  children: React.ReactNode;
}) {
  return (
    <div className="prefs-row">
      <div className="label">
        {label}
        {hint && <span className="hint">{hint}</span>}
      </div>
      {children}
    </div>
  );
}

/** Click, then press a key combo; renders e.g. "Alt+Shift+V". */
export function HotkeyInput({
  value,
  onChange,
}: {
  value: string;
  onChange: (hotkey: string) => void;
}) {
  const [recording, setRecording] = useState(false);

  const onKeyDown = (e: React.KeyboardEvent) => {
    if (!recording) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      setRecording(false);
      return;
    }
    const mods: string[] = [];
    if (e.ctrlKey) mods.push("Control");
    if (e.metaKey) mods.push("Super");
    if (e.altKey) mods.push("Alt");
    if (e.shiftKey) mods.push("Shift");
    let key = "";
    if (e.code.startsWith("Key")) key = e.code.slice(3);
    else if (e.code.startsWith("Digit")) key = e.code.slice(5);
    else if (/^F\d{1,2}$/.test(e.code)) key = e.code;
    else if (e.code === "Space") key = "Space";
    else if (e.code === "Enter") key = "Enter";
    else if (e.code === "Backquote") key = "`";
    else if (e.code === "Comma") key = ",";
    else if (e.code === "Period") key = ".";
    else return; // modifier-only or unsupported key: keep recording
    if (mods.length === 0 && !/^F\d{1,2}$/.test(key)) return; // require a modifier
    onChange([...mods, key].join("+"));
    setRecording(false);
  };

  return (
    <button
      className={`hotkey-input${recording ? " recording" : ""}`}
      onClick={() => setRecording(true)}
      onKeyDown={onKeyDown}
      onBlur={() => setRecording(false)}
    >
      {recording ? "Press keys..." : value || "Click to record"}
    </button>
  );
}
