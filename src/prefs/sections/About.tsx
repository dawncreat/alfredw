import { api } from "../../api";

export default function About() {
  return (
    <div>
      <h1>About AlfredW</h1>
      <div className="section-desc">An Alfred-like launcher for Windows, built with Tauri.</div>

      <div className="prefs-group" style={{ padding: 20, lineHeight: 1.8, fontSize: 13 }}>
        <p>
          <b>AlfredW 0.1.0</b>
        </p>
        <p style={{ color: "#8b8e9c" }}>
          Launch apps, search files, run calculations, search the web, manage clipboard history and
          snippets, and automate anything with workflows.
        </p>
        <p style={{ marginTop: 12 }}>
          <button
            onClick={() =>
              api.execute({ type: "open_url", url: "https://github.com/alfredw/alfredw/releases" })
            }
          >
            Check for Updates on GitHub
          </button>
        </p>
        <p style={{ color: "#6a6d7c", fontSize: 11, marginTop: 12 }}>
          Updates ship as .msi installers on the Releases page; download and run to upgrade in
          place.
        </p>
      </div>
    </div>
  );
}
