import { invoke } from "@tauri-apps/api/core";

// ---- Types mirrored from the Rust backend --------------------------------

export type Action =
  | { type: "open_app"; app_id: string }
  | { type: "open_path"; path: string }
  | { type: "reveal_path"; path: string }
  | { type: "open_url"; url: string }
  | { type: "copy_text"; text: string }
  | { type: "paste_text"; text: string }
  | { type: "paste_clip"; clip_id: number }
  | { type: "system"; command: string }
  | { type: "browse"; path: string }
  | { type: "show_mode"; mode: string }
  | { type: "large_type"; text: string }
  | { type: "terminal"; command: string }
  | { type: "workflow"; workflow_id: string; node_id: string; arg: string }
  | { type: "media"; command: string }
  | { type: "nothing" };

export interface ResultItem {
  id: string;
  title: string;
  subtitle: string;
  icon: { kind: string; value: string };
  category: string;
  action: Action;
  score: number;
  autocomplete?: string;
}

export interface WebSearch {
  keyword: string;
  title: string;
  url: string;
  enabled: boolean;
  isFallback: boolean;
}

export interface CustomHotkey {
  id: string;
  hotkey: string;
  action: string;
}

export interface Settings {
  hotkey: string;
  clipboardHotkey: string;
  theme: string;
  launchAtLogin: boolean;
  clipboardEnabled: boolean;
  clipboardRetentionDays: number;
  snippetExpansion: boolean;
  searchScopes: string[];
  indexExclude: string[];
  webSearches: WebSearch[];
  terminalPrefixEnabled: boolean;
  bookmarksEnabled: boolean;
  contactsEnabled: boolean;
  contactsFolder: string;
  musicEnabled: boolean;
  customHotkeys: CustomHotkey[];
  maxResults: number;
}

export interface Theme {
  id: string;
  name: string;
  builtin: boolean;
  colors: Record<string, string>;
  fontFamily: string;
  inputFontSize: number;
  titleFontSize: number;
  subtitleFontSize: number;
  radius: number;
  opacity: number;
  blur: number;
}

export interface ClipRow {
  id: number;
  kind: string;
  preview: string;
  text: string | null;
  created: number;
  pinned: boolean;
  width: number | null;
  height: number | null;
}

export interface Snippet {
  id: string;
  collection: string;
  name: string;
  keyword: string;
  content: string;
  autoExpand: boolean;
}

export interface WorkflowNode {
  id: string;
  kind: string;
  x: number;
  y: number;
  config: Record<string, unknown>;
}

export interface WorkflowConnection {
  from: string;
  to: string;
}

export interface Workflow {
  id: string;
  name: string;
  description: string;
  enabled: boolean;
  nodes: WorkflowNode[];
  connections: WorkflowConnection[];
}

export interface IndexStatus {
  apps: number;
  files: number;
  building: boolean;
}

export interface UsageStats {
  total: number;
  byCategory: [string, number][];
  byDay: [string, number][];
  topItems: [string, number][];
}

// ---- Commands --------------------------------------------------------------

export const api = {
  query: (q: string) => invoke<ResultItem[]>("query", { q }),
  fileActions: (path: string) => invoke<ResultItem[]>("file_actions", { path }),
  execute: (action: Action, itemId?: string, category?: string) =>
    invoke<void>("execute", { action, itemId: itemId ?? null, category: category ?? null }),
  hideWindow: () => invoke<void>("hide_window"),
  openPreferences: () => invoke<void>("open_preferences"),

  getSettings: () => invoke<Settings>("get_settings"),
  setSettings: (settings: Settings) => invoke<void>("set_settings", { settings }),

  listThemes: () => invoke<Theme[]>("list_themes"),
  getActiveTheme: () => invoke<Theme>("get_active_theme"),
  saveTheme: (themeData: Theme) => invoke<void>("save_theme", { themeData }),
  deleteTheme: (themeId: string) => invoke<void>("delete_theme", { themeId }),
  themeImport: (path: string) => invoke<Theme>("theme_import", { path }),
  themeExport: (themeId: string, destPath: string) =>
    invoke<void>("theme_export", { themeId, destPath }),

  clipHistory: (filter: string) => invoke<ClipRow[]>("clip_history", { filter }),
  clipImage: (id: number) =>
    invoke<{ rgbaBase64: string; width: number; height: number } | null>("clip_image", { id }),
  clipDelete: (id: number) => invoke<void>("clip_delete", { id }),
  clipTogglePin: (id: number) => invoke<void>("clip_toggle_pin", { id }),
  clipClear: () => invoke<void>("clip_clear"),

  snippetsList: () => invoke<Snippet[]>("snippets_list"),
  snippetSave: (snippet: Snippet) => invoke<void>("snippet_save", { snippet }),
  snippetDelete: (id: string) => invoke<void>("snippet_delete", { id }),
  pasteSnippet: (id: string) => invoke<void>("paste_snippet", { id }),

  workflowsList: () => invoke<Workflow[]>("workflows_list"),
  workflowSave: (wf: Workflow) => invoke<void>("workflow_save", { wf }),
  workflowDelete: (workflowId: string) => invoke<void>("workflow_delete", { workflowId }),
  workflowImport: (bundlePath: string) => invoke<Workflow>("workflow_import", { bundlePath }),
  workflowExport: (workflowId: string, destPath: string) =>
    invoke<void>("workflow_export", { workflowId, destPath }),
  workflowRun: (workflowId: string, nodeId: string, arg: string) =>
    invoke<void>("workflow_run", { workflowId, nodeId, arg }),

  indexStatus: () => invoke<IndexStatus>("index_status"),
  rebuildIndexes: () => invoke<void>("rebuild_indexes"),
  usageStats: () => invoke<UsageStats>("usage_stats"),
};

export const ICONS: Record<string, string> = {
  app: "🚀",
  doc: "📄",
  folder: "📁",
  calc: "🧮",
  web: "🌐",
  bookmark: "🔖",
  contact: "👤",
  music: "🎵",
  terminal: "💻",
  clipboard: "📋",
  snippet: "✂️",
  workflow: "⚙️",
  lock: "🔒",
  sleep: "🌙",
  restart: "🔄",
  power: "⏻",
  logout: "🚪",
  trash: "🗑️",
  volume: "🔊",
  gear: "⚙️",
  largetype: "🔍",
};

export function iconFor(item: ResultItem): string {
  if (item.icon.kind === "emoji") return item.icon.value;
  return ICONS[item.icon.value] ?? "▫️";
}
