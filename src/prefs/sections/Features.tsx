import { open } from "@tauri-apps/plugin-dialog";
import { SectionProps } from "../PrefsApp";
import { Row, Toggle } from "../shared";

export default function Features({ settings, update }: SectionProps) {
  const pickContactsFolder = async () => {
    const dir = await open({ directory: true, multiple: false });
    if (typeof dir === "string") update({ contactsFolder: dir });
  };

  return (
    <div>
      <h1>Features</h1>
      <div className="section-desc">Enable or disable individual result providers.</div>

      <div className="prefs-group">
        <Row label="Terminal prefix" hint="Type '> command' to run it in a terminal">
          <Toggle
            on={settings.terminalPrefixEnabled}
            onChange={(terminalPrefixEnabled) => update({ terminalPrefixEnabled })}
          />
        </Row>
        <Row label="Browser bookmarks" hint="Searches Chrome, Edge, Brave and Firefox bookmarks">
          <Toggle
            on={settings.bookmarksEnabled}
            onChange={(bookmarksEnabled) => update({ bookmarksEnabled })}
          />
        </Row>
        <Row label="Music mini-player" hint="play / pause / next / previous media controls">
          <Toggle
            on={settings.musicEnabled}
            onChange={(musicEnabled) => update({ musicEnabled })}
          />
        </Row>
      </div>

      <div className="prefs-group">
        <Row label="Contacts" hint="Searches .vcf (vCard) files from a folder you choose">
          <Toggle
            on={settings.contactsEnabled}
            onChange={(contactsEnabled) => update({ contactsEnabled })}
          />
        </Row>
        <Row label="Contacts folder" hint={settings.contactsFolder || "No folder selected"}>
          <button onClick={pickContactsFolder}>Choose Folder...</button>
        </Row>
      </div>
    </div>
  );
}
