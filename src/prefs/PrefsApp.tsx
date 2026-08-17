import { useCallback, useEffect, useState } from "react";
import { api, Settings } from "../api";
import "./prefs.css";
import General from "./sections/General";
import Features from "./sections/Features";
import FileSearch from "./sections/FileSearch";
import WebSearches from "./sections/WebSearches";
import ClipboardPrefs from "./sections/ClipboardPrefs";
import SnippetsPrefs from "./sections/SnippetsPrefs";
import Workflows from "./sections/Workflows";
import Themes from "./sections/Themes";
import Hotkeys from "./sections/Hotkeys";
import Stats from "./sections/Stats";
import About from "./sections/About";

const SECTIONS = [
  ["general", "General"],
  ["features", "Features"],
  ["filesearch", "File Search"],
  ["websearch", "Web Search"],
  ["clipboard", "Clipboard"],
  ["snippets", "Snippets"],
  ["workflows", "Workflows"],
  ["themes", "Appearance"],
  ["hotkeys", "Hotkeys"],
  ["stats", "Usage"],
  ["about", "About"],
] as const;

type SectionId = (typeof SECTIONS)[number][0];

export interface SectionProps {
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
}

export default function PrefsApp() {
  const [section, setSection] = useState<SectionId>("general");
  const [settings, setSettings] = useState<Settings | null>(null);

  useEffect(() => {
    api.getSettings().then(setSettings).catch(console.error);
  }, []);

  const update = useCallback((patch: Partial<Settings>) => {
    setSettings((prev) => {
      if (!prev) return prev;
      const next = { ...prev, ...patch };
      api.setSettings(next).catch(console.error);
      return next;
    });
  }, []);

  if (!settings) return <div className="prefs" />;

  const props: SectionProps = { settings, update };

  return (
    <div className="prefs">
      <div className="prefs-sidebar">
        <div className="brand">AlfredW</div>
        {SECTIONS.map(([id, label]) => (
          <button
            key={id}
            className={`prefs-nav-item${section === id ? " active" : ""}`}
            onClick={() => setSection(id)}
          >
            {label}
          </button>
        ))}
      </div>
      <div className="prefs-content">
        {section === "general" && <General {...props} />}
        {section === "features" && <Features {...props} />}
        {section === "filesearch" && <FileSearch {...props} />}
        {section === "websearch" && <WebSearches {...props} />}
        {section === "clipboard" && <ClipboardPrefs {...props} />}
        {section === "snippets" && <SnippetsPrefs {...props} />}
        {section === "workflows" && <Workflows />}
        {section === "themes" && <Themes {...props} />}
        {section === "hotkeys" && <Hotkeys {...props} />}
        {section === "stats" && <Stats />}
        {section === "about" && <About />}
      </div>
    </div>
  );
}
