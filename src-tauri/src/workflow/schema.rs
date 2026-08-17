use serde::{Deserialize, Serialize};

/// Node kinds:
/// - "trigger.hotkey"      config: { "hotkey": "Alt+Shift+1" }
/// - "input.keyword"       config: { "keyword", "title", "subtitle" }
/// - "input.scriptfilter"  config: { "keyword", "title", "language", "script" }
/// - "action.script"       config: { "language", "script" }
/// - "action.openurl"      config: { "url" }            ({query} placeholder)
/// - "action.openfile"     config: { "path" }
/// - "action.copy"         config: { "text" }
/// - "action.terminal"     config: { "command" }
/// - "output.notification" config: { "title", "text" }
/// - "output.largetype"    config: { "text" }
/// - "output.clipboard"    config: { "text" }
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub config: serde_json::Value,
}

impl Node {
    pub fn cfg(&self, key: &str) -> String {
        self.config
            .get(key)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workflow {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub nodes: Vec<Node>,
    #[serde(default)]
    pub connections: Vec<Connection>,
}

fn default_true() -> bool {
    true
}

impl Workflow {
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn successors(&self, node_id: &str) -> Vec<&Node> {
        self.connections
            .iter()
            .filter(|c| c.from == node_id)
            .filter_map(|c| self.node(&c.to))
            .collect()
    }
}

/// Alfred Script Filter JSON protocol (the de-facto standard):
/// `{"items": [{"uid", "title", "subtitle", "arg", "autocomplete", "valid"}]}`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptFilterOutput {
    #[serde(default)]
    pub items: Vec<ScriptFilterItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptFilterItem {
    #[serde(default)]
    pub uid: Option<String>,
    pub title: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub arg: Option<String>,
    #[serde(default)]
    pub autocomplete: Option<String>,
    #[serde(default = "default_true")]
    pub valid: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_alfred_script_filter_json() {
        let json = r#"{"items":[{"uid":"a","title":"Result A","subtitle":"sub","arg":"a-arg"},{"title":"Result B"}]}"#;
        let out: ScriptFilterOutput = serde_json::from_str(json).unwrap();
        assert_eq!(out.items.len(), 2);
        assert_eq!(out.items[0].title, "Result A");
        assert_eq!(out.items[0].arg.as_deref(), Some("a-arg"));
        assert!(out.items[1].valid);
    }

    #[test]
    fn graph_traversal() {
        let wf = Workflow {
            id: "w".into(),
            name: "test".into(),
            description: String::new(),
            enabled: true,
            nodes: vec![
                Node { id: "a".into(), kind: "input.keyword".into(), x: 0.0, y: 0.0, config: serde_json::json!({"keyword": "hi"}) },
                Node { id: "b".into(), kind: "output.notification".into(), x: 0.0, y: 0.0, config: serde_json::json!({}) },
            ],
            connections: vec![Connection { from: "a".into(), to: "b".into() }],
        };
        let next = wf.successors("a");
        assert_eq!(next.len(), 1);
        assert_eq!(next[0].id, "b");
    }
}
