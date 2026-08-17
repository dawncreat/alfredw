import { useState } from "react";
import { WebSearch } from "../../api";
import { SectionProps } from "../PrefsApp";
import { Toggle } from "../shared";

export default function WebSearches({ settings, update }: SectionProps) {
  const [draft, setDraft] = useState<WebSearch>({
    keyword: "",
    title: "",
    url: "",
    enabled: true,
    isFallback: false,
  });

  const setSearches = (webSearches: WebSearch[]) => update({ webSearches });

  const patch = (index: number, changes: Partial<WebSearch>) => {
    const next = settings.webSearches.map((s, i) => (i === index ? { ...s, ...changes } : s));
    setSearches(next);
  };

  const addCustom = () => {
    if (!draft.keyword.trim() || !draft.url.includes("{query}")) return;
    setSearches([
      ...settings.webSearches,
      {
        ...draft,
        keyword: draft.keyword.trim(),
        title: draft.title.trim() || `Search for '{query}'`,
      },
    ]);
    setDraft({ keyword: "", title: "", url: "", enabled: true, isFallback: false });
  };

  return (
    <div>
      <h1>Web Search</h1>
      <div className="section-desc">
        Type a keyword followed by a term, e.g. <b>yt lofi beats</b>. Fallback searches appear when
        nothing else matches. URLs must contain <b>{"{query}"}</b>.
      </div>

      <div className="prefs-group" style={{ padding: "12px 16px" }}>
        <table className="list-table">
          <thead>
            <tr>
              <th style={{ width: 70 }}>Keyword</th>
              <th>Title</th>
              <th>URL</th>
              <th style={{ width: 60 }}>Enabled</th>
              <th style={{ width: 60 }}>Fallback</th>
              <th style={{ width: 60 }} />
            </tr>
          </thead>
          <tbody>
            {settings.webSearches.map((search, i) => (
              <tr key={`${search.keyword}-${i}`}>
                <td>
                  <b>{search.keyword}</b>
                </td>
                <td>{search.title}</td>
                <td style={{ maxWidth: 260, overflow: "hidden", textOverflow: "ellipsis" }}>
                  {search.url}
                </td>
                <td>
                  <Toggle on={search.enabled} onChange={(enabled) => patch(i, { enabled })} />
                </td>
                <td>
                  <Toggle
                    on={search.isFallback}
                    onChange={(isFallback) => patch(i, { isFallback })}
                  />
                </td>
                <td>
                  <button
                    className="danger"
                    onClick={() => setSearches(settings.webSearches.filter((_, j) => j !== i))}
                  >
                    ✕
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="prefs-group" style={{ padding: "14px 16px" }}>
        <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
          <input
            type="text"
            placeholder="keyword"
            style={{ width: 90 }}
            value={draft.keyword}
            onChange={(e) => setDraft({ ...draft, keyword: e.target.value })}
          />
          <input
            type="text"
            placeholder="Search Example for '{query}'"
            style={{ flex: 1, minWidth: 180 }}
            value={draft.title}
            onChange={(e) => setDraft({ ...draft, title: e.target.value })}
          />
          <input
            type="text"
            placeholder="https://example.com/search?q={query}"
            style={{ flex: 2, minWidth: 220 }}
            value={draft.url}
            onChange={(e) => setDraft({ ...draft, url: e.target.value })}
          />
          <button className="primary" onClick={addCustom}>
            Add Custom Search
          </button>
        </div>
      </div>
    </div>
  );
}
