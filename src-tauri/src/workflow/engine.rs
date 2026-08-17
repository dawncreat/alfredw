use super::schema::{ScriptFilterOutput, Workflow};
use super::script;
use crate::types::{Action, Icon, ResultItem};
use anyhow::Result;
use std::path::Path;
use tauri::Emitter;
use tauri_plugin_notification::NotificationExt;

/// Launcher rows contributed by workflows for the current query
/// (keyword inputs and script filters).
pub fn query_matches(
    workflows: &[Workflow],
    query: &str,
    data_dir: &Path,
) -> Vec<ResultItem> {
    let mut items = vec![];
    for wf in workflows.iter().filter(|w| w.enabled) {
        for node in &wf.nodes {
            match node.kind.as_str() {
                "input.keyword" => {
                    let keyword = node.cfg("keyword");
                    if keyword.is_empty() {
                        continue;
                    }
                    if let Some(arg) = match_keyword(&keyword, query) {
                        let title = node.cfg("title");
                        items.push(ResultItem {
                            id: format!("wf:{}:{}", wf.id, node.id),
                            title: if title.is_empty() { wf.name.clone() } else { title }
                                .replace("{query}", &arg),
                            subtitle: {
                                let s = node.cfg("subtitle");
                                if s.is_empty() { wf.name.clone() } else { s.replace("{query}", &arg) }
                            },
                            icon: Icon::builtin("workflow"),
                            category: "workflow".into(),
                            action: Action::Workflow {
                                workflow_id: wf.id.clone(),
                                node_id: node.id.clone(),
                                arg,
                            },
                            score: 950,
                            autocomplete: None,
                        });
                    }
                }
                "input.scriptfilter" => {
                    let keyword = node.cfg("keyword");
                    if keyword.is_empty() {
                        continue;
                    }
                    if let Some(arg) = match_keyword(&keyword, query) {
                        let wf_dir = super::workflows_dir(data_dir).join(&wf.id);
                        let output =
                            script::run(&node.cfg("language"), &node.cfg("script"), &arg, &wf_dir);
                        match output {
                            Ok(stdout) => {
                                if let Ok(parsed) =
                                    serde_json::from_str::<ScriptFilterOutput>(&stdout)
                                {
                                    for (i, item) in parsed.items.into_iter().take(20).enumerate() {
                                        items.push(ResultItem {
                                            id: format!(
                                                "wf:{}:{}:{}",
                                                wf.id,
                                                node.id,
                                                item.uid.clone().unwrap_or_else(|| i.to_string())
                                            ),
                                            title: item.title,
                                            subtitle: item.subtitle.unwrap_or_default(),
                                            icon: Icon::builtin("workflow"),
                                            category: "workflow".into(),
                                            action: if item.valid {
                                                Action::Workflow {
                                                    workflow_id: wf.id.clone(),
                                                    node_id: node.id.clone(),
                                                    arg: item.arg.unwrap_or_default(),
                                                }
                                            } else {
                                                Action::Nothing
                                            },
                                            score: 940 - i as i64,
                                            autocomplete: item.autocomplete,
                                        });
                                    }
                                }
                            }
                            Err(e) => {
                                items.push(ResultItem {
                                    id: format!("wf-err:{}:{}", wf.id, node.id),
                                    title: format!("{}: script error", wf.name),
                                    subtitle: e.to_string().chars().take(120).collect(),
                                    icon: Icon::builtin("workflow"),
                                    category: "workflow".into(),
                                    action: Action::Nothing,
                                    score: 900,
                                    autocomplete: None,
                                });
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    items
}

/// "kw" matches bare keyword (arg = "") and "kw some text" (arg = "some text").
fn match_keyword(keyword: &str, query: &str) -> Option<String> {
    if query == keyword {
        return Some(String::new());
    }
    query
        .strip_prefix(keyword)
        .and_then(|rest| rest.strip_prefix(' '))
        .map(|rest| rest.trim().to_string())
}

/// Executes the graph downstream of `node_id`, threading `arg` through.
/// For trigger/input nodes execution starts at their successors.
pub fn run_from(
    app: &tauri::AppHandle,
    workflow: &Workflow,
    node_id: &str,
    arg: &str,
    data_dir: &Path,
) -> Result<()> {
    let node = workflow
        .node(node_id)
        .ok_or_else(|| anyhow::anyhow!("node not found: {node_id}"))?;
    let starts_downstream = matches!(
        node.kind.as_str(),
        "trigger.hotkey" | "input.keyword" | "input.scriptfilter"
    );
    if starts_downstream {
        for next in workflow.successors(node_id) {
            execute_chain(app, workflow, &next.id, arg, data_dir, 0)?;
        }
        Ok(())
    } else {
        execute_chain(app, workflow, node_id, arg, data_dir, 0)
    }
}

fn execute_chain(
    app: &tauri::AppHandle,
    workflow: &Workflow,
    node_id: &str,
    arg: &str,
    data_dir: &Path,
    depth: usize,
) -> Result<()> {
    if depth > 16 {
        return Err(anyhow::anyhow!("workflow too deep (cycle?)"));
    }
    let Some(node) = workflow.node(node_id) else { return Ok(()) };
    let wf_dir = super::workflows_dir(data_dir).join(&workflow.id);
    let mut next_arg = arg.to_string();

    match node.kind.as_str() {
        "action.script" => {
            let stdout = script::run(&node.cfg("language"), &node.cfg("script"), arg, &wf_dir)?;
            next_arg = stdout.trim().to_string();
        }
        "action.openurl" => {
            let url = node
                .cfg("url")
                .replace("{query}", &urlencoding::encode(arg));
            tauri_plugin_opener::open_url(&url, None::<&str>)?;
        }
        "action.openfile" => {
            let path = node.cfg("path").replace("{query}", arg);
            tauri_plugin_opener::open_path(&path, None::<&str>)?;
        }
        "action.copy" => {
            let text = template(&node.cfg("text"), arg);
            let mut clipboard =
                arboard::Clipboard::new().map_err(|e| anyhow::anyhow!("{e}"))?;
            clipboard.set_text(text).map_err(|e| anyhow::anyhow!("{e}"))?;
        }
        "action.terminal" => {
            let command = template(&node.cfg("command"), arg);
            crate::platform::current().open_terminal(Some(&command))?;
        }
        "output.notification" => {
            let title = template(&node.cfg("title"), arg);
            let text = template(&node.cfg("text"), arg);
            app.notification()
                .builder()
                .title(if title.is_empty() { "AlfredW".into() } else { title })
                .body(text)
                .show()?;
        }
        "output.largetype" => {
            let text = template(&node.cfg("text"), arg);
            crate::show_large_type(app, &text);
        }
        "output.clipboard" => {
            let text = template(&node.cfg("text"), arg);
            let mut clipboard =
                arboard::Clipboard::new().map_err(|e| anyhow::anyhow!("{e}"))?;
            clipboard.set_text(text).map_err(|e| anyhow::anyhow!("{e}"))?;
        }
        _ => {}
    }

    for next in workflow.successors(node_id) {
        execute_chain(app, workflow, &next.id, &next_arg, data_dir, depth + 1)?;
    }
    let _ = app.emit("workflow-ran", &workflow.id);
    Ok(())
}

/// `{query}` templating; an empty template passes the arg straight through.
fn template(text: &str, arg: &str) -> String {
    if text.is_empty() {
        arg.to_string()
    } else {
        text.replace("{query}", arg)
    }
}
