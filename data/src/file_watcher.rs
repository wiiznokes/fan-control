use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};

#[derive(Default)]
pub struct FileWatcher {
    path: Option<PathBuf>,
    watcher: Option<RecommendedWatcher>,
    changed: Arc<AtomicBool>,
}

impl FileWatcher {
    pub fn has_changed(&mut self, path: Option<PathBuf>) -> bool {
        if self.path != path {
            self.changed = Default::default();
            self.watcher = path.as_ref().and_then(|path| {
                watch(path, self.changed.clone())
                    .inspect_err(|e| warn!("can't watch {}: {e}", path.display()))
                    .ok()
            });
            self.path = path;
        }

        self.changed.swap(false, Ordering::Relaxed)
    }
}

fn watch(path: &Path, changed: Arc<AtomicBool>) -> notify::Result<RecommendedWatcher> {
    let path = fs::canonicalize(path)?;
    let dir = path.parent().unwrap().to_path_buf();

    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        if let Ok(event) = event
            && !event.kind.is_access()
            && event.paths.contains(&path)
        {
            changed.store(true, Ordering::Relaxed);
        }
    })?;

    // some editors replace the file, which would stop a watch on the file itself
    watcher.watch(&dir, RecursiveMode::NonRecursive)?;
    Ok(watcher)
}
