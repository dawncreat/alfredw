import { useCallback, useEffect, useMemo, useState } from "react";
import {
  ReactFlow,
  Background,
  Controls,
  addEdge,
  applyEdgeChanges,
  applyNodeChanges,
  type Node as FlowNode,
  type Edge as FlowEdge,
  type NodeChange,
  type EdgeChange,
  type Connection as FlowConnection,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import { open, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { api, Workflow, WorkflowNode } from "../../api";
import { HotkeyInput } from "../shared";

const NODE_KINDS: Record<string, { label: string; fields: [string, string][] }> = {
  "trigger.hotkey": { label: "Hotkey Trigger", fields: [["hotkey", "Hotkey"]] },
  "input.keyword": {
    label: "Keyword Input",
    fields: [
      ["keyword", "Keyword"],
      ["title", "Title ({query})"],
      ["subtitle", "Subtitle"],
    ],
  },
  "input.scriptfilter": {
    label: "Script Filter",
    fields: [
      ["keyword", "Keyword"],
      ["language", "Language"],
      ["script", "Script (prints Alfred JSON)"],
    ],
  },
  "action.script": {
    label: "Run Script",
    fields: [
      ["language", "Language"],
      ["script", "Script"],
    ],
  },
  "action.openurl": { label: "Open URL", fields: [["url", "URL ({query})"]] },
  "action.openfile": { label: "Open File", fields: [["path", "Path"]] },
  "action.copy": { label: "Copy to Clipboard", fields: [["text", "Text ({query})"]] },
  "action.terminal": { label: "Terminal Command", fields: [["command", "Command ({query})"]] },
  "output.notification": {
    label: "Notification",
    fields: [
      ["title", "Title"],
      ["text", "Text ({query})"],
    ],
  },
  "output.largetype": { label: "Large Type", fields: [["text", "Text ({query})"]] },
  "output.clipboard": { label: "Copy Output", fields: [["text", "Text ({query})"]] },
};

const LANGUAGES = ["powershell", "cmd", "bash", "python", "node"];

function nodeLabel(node: WorkflowNode): string {
  const def = NODE_KINDS[node.kind];
  const extra =
    (node.config.keyword as string) ||
    (node.config.hotkey as string) ||
    (node.config.url as string) ||
    "";
  return `${def?.label ?? node.kind}${extra ? `\n${extra}` : ""}`;
}

export default function Workflows() {
  const [workflows, setWorkflows] = useState<Workflow[]>([]);
  const [current, setCurrent] = useState<Workflow | null>(null);
  const [selectedNode, setSelectedNode] = useState<string | null>(null);
  const [dirty, setDirty] = useState(false);

  const refresh = useCallback(async () => {
    const list = await api.workflowsList();
    setWorkflows(list);
    return list;
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const flowNodes: FlowNode[] = useMemo(
    () =>
      (current?.nodes ?? []).map((n) => ({
        id: n.id,
        position: { x: n.x, y: n.y },
        data: { label: nodeLabel(n) },
        style: {
          background: n.kind.startsWith("trigger")
            ? "#4a3800"
            : n.kind.startsWith("input")
              ? "#0e3a5c"
              : n.kind.startsWith("output")
                ? "#274018"
                : "#3a2450",
          color: "#eee",
          border: selectedNode === n.id ? "2px solid #5b6cff" : "1px solid #555",
          borderRadius: 8,
          fontSize: 11,
          whiteSpace: "pre-wrap",
          width: 160,
        },
      })),
    [current, selectedNode],
  );

  const flowEdges: FlowEdge[] = useMemo(
    () =>
      (current?.connections ?? []).map((c) => ({
        id: `${c.from}->${c.to}`,
        source: c.from,
        target: c.to,
        animated: true,
      })),
    [current],
  );

  const mutate = (fn: (wf: Workflow) => Workflow) => {
    setCurrent((wf) => (wf ? fn(wf) : wf));
    setDirty(true);
  };

  const onNodesChange = useCallback((changes: NodeChange[]) => {
    setCurrent((wf) => {
      if (!wf) return wf;
      const updated = applyNodeChanges(
        changes,
        wf.nodes.map((n) => ({
          id: n.id,
          position: { x: n.x, y: n.y },
          data: { label: "" },
        })),
      );
      const posById = new Map(updated.map((u) => [u.id, u.position]));
      const removed = new Set(
        changes.filter((c) => c.type === "remove").map((c) => (c as { id: string }).id),
      );
      return {
        ...wf,
        nodes: wf.nodes
          .filter((n) => !removed.has(n.id))
          .map((n) => {
            const pos = posById.get(n.id);
            return pos ? { ...n, x: pos.x, y: pos.y } : n;
          }),
        connections: wf.connections.filter((c) => !removed.has(c.from) && !removed.has(c.to)),
      };
    });
    setDirty(true);
  }, []);

  const onEdgesChange = useCallback((changes: EdgeChange[]) => {
    setCurrent((wf) => {
      if (!wf) return wf;
      const edges = wf.connections.map((c) => ({
        id: `${c.from}->${c.to}`,
        source: c.from,
        target: c.to,
      }));
      const next = applyEdgeChanges(changes, edges);
      return { ...wf, connections: next.map((e) => ({ from: e.source, to: e.target })) };
    });
    setDirty(true);
  }, []);

  const onConnect = useCallback((connection: FlowConnection) => {
    setCurrent((wf) => {
      if (!wf || !connection.source || !connection.target) return wf;
      const edges = wf.connections.map((c) => ({
        id: `${c.from}->${c.to}`,
        source: c.from,
        target: c.to,
      }));
      const next = addEdge(connection, edges);
      return { ...wf, connections: next.map((e) => ({ from: e.source, to: e.target })) };
    });
    setDirty(true);
  }, []);

  const addNode = (kind: string) => {
    mutate((wf) => ({
      ...wf,
      nodes: [
        ...wf.nodes,
        {
          id: crypto.randomUUID(),
          kind,
          x: 60 + Math.random() * 240,
          y: 60 + Math.random() * 180,
          config: kind.includes("script") ? { language: "powershell" } : {},
        },
      ],
    }));
  };

  const createWorkflow = async () => {
    const wf: Workflow = {
      id: crypto.randomUUID(),
      name: "New Workflow",
      description: "",
      enabled: true,
      nodes: [],
      connections: [],
    };
    await api.workflowSave(wf);
    const list = await refresh();
    setCurrent(list.find((w) => w.id === wf.id) ?? wf);
    setDirty(false);
  };

  const saveCurrent = async () => {
    if (!current) return;
    await api.workflowSave(current);
    await refresh();
    setDirty(false);
  };

  const deleteCurrent = async () => {
    if (!current) return;
    await api.workflowDelete(current.id);
    setCurrent(null);
    await refresh();
  };

  const importWorkflow = async () => {
    const file = await open({
      multiple: false,
      filters: [{ name: "AlfredW Workflow", extensions: ["alfredwworkflow", "zip"] }],
    });
    if (typeof file === "string") {
      await api.workflowImport(file);
      await refresh();
    }
  };

  const exportCurrent = async () => {
    if (!current) return;
    const dest = await saveDialog({
      defaultPath: `${current.name.replace(/\s+/g, "-")}.alfredwworkflow`,
      filters: [{ name: "AlfredW Workflow", extensions: ["alfredwworkflow"] }],
    });
    if (dest) await api.workflowExport(current.id, dest);
  };

  const node = current?.nodes.find((n) => n.id === selectedNode) ?? null;

  return (
    <div>
      <h1>Workflows</h1>
      <div className="section-desc">
        Connect triggers, inputs, actions and outputs into automations. Script Filters use Alfred's
        JSON format, so existing script-filter knowledge ports straight over.
      </div>

      <div className="wf-layout">
        <div className="wf-list">
          <div style={{ display: "flex", gap: 6 }}>
            <button className="primary" onClick={createWorkflow}>
              New
            </button>
            <button onClick={importWorkflow}>Import...</button>
          </div>
          {workflows.map((wf) => (
            <div
              key={wf.id}
              className={`wf-card${current?.id === wf.id ? " active" : ""}`}
              onClick={() => {
                setCurrent(structuredClone(wf));
                setSelectedNode(null);
                setDirty(false);
              }}
            >
              <div className="name">
                {wf.enabled ? "" : "⏸ "}
                {wf.name}
              </div>
              <div className="desc">{wf.description || `${wf.nodes.length} nodes`}</div>
            </div>
          ))}
        </div>

        {current ? (
          <div className="wf-editor">
            <div className="wf-toolbar">
              <input
                type="text"
                value={current.name}
                onChange={(e) => mutate((wf) => ({ ...wf, name: e.target.value }))}
                style={{ width: 180 }}
              />
              <input
                type="text"
                placeholder="Description"
                value={current.description}
                onChange={(e) => mutate((wf) => ({ ...wf, description: e.target.value }))}
                style={{ flex: 1, minWidth: 120 }}
              />
              <select value="" onChange={(e) => e.target.value && addNode(e.target.value)}>
                <option value="">+ Add node...</option>
                {Object.entries(NODE_KINDS).map(([kind, def]) => (
                  <option key={kind} value={kind}>
                    {def.label}
                  </option>
                ))}
              </select>
              <button
                onClick={() => mutate((wf) => ({ ...wf, enabled: !wf.enabled }))}
              >
                {current.enabled ? "Disable" : "Enable"}
              </button>
              <button onClick={exportCurrent}>Export...</button>
              <button className="danger" onClick={deleteCurrent}>
                Delete
              </button>
              <button className="primary" onClick={saveCurrent}>
                {dirty ? "Save*" : "Save"}
              </button>
            </div>

            <div className="wf-canvas">
              <ReactFlow
                nodes={flowNodes}
                edges={flowEdges}
                onNodesChange={onNodesChange}
                onEdgesChange={onEdgesChange}
                onConnect={onConnect}
                onNodeClick={(_, n) => setSelectedNode(n.id)}
                onPaneClick={() => setSelectedNode(null)}
                fitView
                colorMode="dark"
              >
                <Background />
                <Controls />
              </ReactFlow>
            </div>

            {node && (
              <div className="wf-config">
                <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 8 }}>
                  {NODE_KINDS[node.kind]?.label ?? node.kind}
                </div>
                {(NODE_KINDS[node.kind]?.fields ?? []).map(([key, label]) => (
                  <div className="field" key={key}>
                    <label>{label}</label>
                    {key === "script" ? (
                      <textarea
                        value={(node.config[key] as string) ?? ""}
                        onChange={(e) => patchNodeConfig(mutate, node.id, key, e.target.value)}
                      />
                    ) : key === "language" ? (
                      <select
                        value={(node.config[key] as string) ?? "powershell"}
                        onChange={(e) => patchNodeConfig(mutate, node.id, key, e.target.value)}
                      >
                        {LANGUAGES.map((lang) => (
                          <option key={lang} value={lang}>
                            {lang}
                          </option>
                        ))}
                      </select>
                    ) : key === "hotkey" ? (
                      <HotkeyInput
                        value={(node.config[key] as string) ?? ""}
                        onChange={(v) => patchNodeConfig(mutate, node.id, key, v)}
                      />
                    ) : (
                      <input
                        type="text"
                        value={(node.config[key] as string) ?? ""}
                        onChange={(e) => patchNodeConfig(mutate, node.id, key, e.target.value)}
                      />
                    )}
                  </div>
                ))}
                <div style={{ display: "flex", gap: 8, marginTop: 8 }}>
                  <button
                    onClick={() => api.workflowRun(current.id, node.id, "test").catch(console.error)}
                  >
                    ▶ Test from here
                  </button>
                  <button
                    className="danger"
                    onClick={() => {
                      mutate((wf) => ({
                        ...wf,
                        nodes: wf.nodes.filter((n) => n.id !== node.id),
                        connections: wf.connections.filter(
                          (c) => c.from !== node.id && c.to !== node.id,
                        ),
                      }));
                      setSelectedNode(null);
                    }}
                  >
                    Remove node
                  </button>
                </div>
              </div>
            )}
          </div>
        ) : (
          <div className="wf-editor">
            <div className="prefs-group" style={{ padding: 24, textAlign: "center" }}>
              Select a workflow on the left, or create a new one.
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

function patchNodeConfig(
  mutate: (fn: (wf: Workflow) => Workflow) => void,
  nodeId: string,
  key: string,
  value: string,
) {
  mutate((wf) => ({
    ...wf,
    nodes: wf.nodes.map((n) =>
      n.id === nodeId ? { ...n, config: { ...n.config, [key]: value } } : n,
    ),
  }));
}
