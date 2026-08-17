import { useEffect, useState } from "react";
import { api, UsageStats } from "../../api";

export default function Stats() {
  const [stats, setStats] = useState<UsageStats | null>(null);

  useEffect(() => {
    api.usageStats().then(setStats).catch(() => {});
  }, []);

  if (!stats) return <div />;

  return (
    <div>
      <h1>Usage</h1>
      <div className="section-desc">
        {stats.total.toLocaleString()} actions performed. AlfredW learns from this to rank your
        results.
      </div>

      <div className="prefs-group" style={{ padding: 16 }}>
        <h3 style={{ fontSize: 13, marginBottom: 8 }}>Last 14 days</h3>
        <Bars data={stats.byDay} />
      </div>

      <div className="prefs-group" style={{ padding: 16 }}>
        <h3 style={{ fontSize: 13, marginBottom: 8 }}>By category</h3>
        <Bars data={stats.byCategory} />
      </div>

      <div className="prefs-group" style={{ padding: 16 }}>
        <h3 style={{ fontSize: 13, marginBottom: 8 }}>Most used</h3>
        <Bars data={stats.topItems.map(([id, n]) => [prettyItemId(id), n])} />
      </div>
    </div>
  );
}

function prettyItemId(id: string): string {
  const withoutPrefix = id.replace(/^(app|uwp|file|web|system|wf|snippet|bm|contact|media):/, "");
  const parts = withoutPrefix.split(/[\\/]/);
  return parts[parts.length - 1] || withoutPrefix;
}

function Bars({ data }: { data: [string, number][] }) {
  const max = Math.max(1, ...data.map(([, n]) => n));
  if (data.length === 0) return <div style={{ color: "#8b8e9c", fontSize: 12 }}>No data yet</div>;
  return (
    <div>
      {data.map(([label, n], i) => (
        <div className="stat-bar-row" key={`${label}-${i}`}>
          <div className="bar-label">{label}</div>
          <div className="bar-track">
            <div className="bar-fill" style={{ width: `${(n / max) * 100}%` }} />
          </div>
          <div className="bar-value">{n}</div>
        </div>
      ))}
    </div>
  );
}
