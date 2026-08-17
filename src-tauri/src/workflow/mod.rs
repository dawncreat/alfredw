pub mod engine;
pub mod schema;
pub mod script;

use schema::Workflow;
use std::path::{Path, PathBuf};

pub fn workflows_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("workflows")
}

pub fn load_all(data_dir: &Path) -> Vec<Workflow> {
    let dir = workflows_dir(data_dir);
    let mut workflows = vec![];
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let file = entry.path().join("workflow.json");
            if let Ok(text) = std::fs::read_to_string(&file) {
                if let Ok(wf) = serde_json::from_str::<Workflow>(&text) {
                    workflows.push(wf);
                }
            }
        }
    }
    workflows.sort_by(|a, b| a.name.cmp(&b.name));
    workflows
}

pub fn save(data_dir: &Path, workflow: &Workflow) -> anyhow::Result<()> {
    let dir = workflows_dir(data_dir).join(&workflow.id);
    std::fs::create_dir_all(&dir)?;
    let text = serde_json::to_string_pretty(workflow)?;
    std::fs::write(dir.join("workflow.json"), text)?;
    Ok(())
}

pub fn delete(data_dir: &Path, workflow_id: &str) -> anyhow::Result<()> {
    let dir = workflows_dir(data_dir).join(workflow_id);
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    Ok(())
}

/// Export a workflow as a zipped `.alfredwworkflow` bundle.
pub fn export(data_dir: &Path, workflow_id: &str, dest: &Path) -> anyhow::Result<()> {
    let dir = workflows_dir(data_dir).join(workflow_id);
    let file = std::fs::File::create(dest)?;
    let mut zip = zip::ZipWriter::new(file);
    let options: zip::write::SimpleFileOptions = Default::default();
    for entry in walkdir::WalkDir::new(&dir).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            let rel = entry.path().strip_prefix(&dir)?.to_string_lossy().to_string();
            zip.start_file(rel, options)?;
            let bytes = std::fs::read(entry.path())?;
            use std::io::Write;
            zip.write_all(&bytes)?;
        }
    }
    zip.finish()?;
    Ok(())
}

/// Import a `.alfredwworkflow` bundle; the workflow gets a fresh id to avoid
/// clobbering an existing one.
pub fn import(data_dir: &Path, bundle: &Path) -> anyhow::Result<Workflow> {
    let file = std::fs::File::open(bundle)?;
    let mut archive = zip::ZipArchive::new(file)?;
    let mut manifest = String::new();
    {
        use std::io::Read;
        let mut entry = archive.by_name("workflow.json")?;
        entry.read_to_string(&mut manifest)?;
    }
    let mut workflow: Workflow = serde_json::from_str(&manifest)?;
    workflow.id = uuid::Uuid::new_v4().to_string();
    save(data_dir, &workflow)?;

    // Extract any auxiliary files (scripts, icons) alongside the manifest.
    let dir = workflows_dir(data_dir).join(&workflow.id);
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        if name == "workflow.json" || name.contains("..") {
            continue;
        }
        let dest = dir.join(&name);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut out = std::fs::File::create(&dest)?;
        std::io::copy(&mut entry, &mut out)?;
    }
    Ok(workflow)
}
