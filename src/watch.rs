use crate::UserEvent;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::ffi::OsStr;
use std::path::Path;
use tao::event_loop::EventLoopProxy;

pub fn start(file: &Path, proxy: EventLoopProxy<UserEvent>) -> Option<RecommendedWatcher> {
    let path = file.to_path_buf();
    watch_file(file, move || {
        let _ = proxy.send_event(UserEvent::Reload(path.clone()));
    })
    .ok()
}

fn watch_file(
    file: &Path,
    reload: impl Fn() + Send + 'static,
) -> notify::Result<RecommendedWatcher> {
    let dir = file.parent().ok_or_else(notify::Error::path_not_found)?;
    let name = file
        .file_name()
        .ok_or_else(notify::Error::path_not_found)?
        .to_owned();
    let mut watcher = notify::recommended_watcher(move |result: notify::Result<Event>| {
        if let Ok(event) = result
            && affects_file(&event, &name)
        {
            reload();
        }
    })?;
    watcher.watch(dir, RecursiveMode::NonRecursive)?;
    Ok(watcher)
}

fn affects_file(event: &Event, name: &OsStr) -> bool {
    if event.need_rescan() {
        return true;
    }
    matches!(
        event.kind,
        EventKind::Modify(_) | EventKind::Create(_) | EventKind::Remove(_)
    ) && event
        .paths
        .iter()
        .filter_map(|path| path.file_name())
        .any(|filename| {
            if cfg!(windows) {
                filename.to_string_lossy().to_lowercase() == name.to_string_lossy().to_lowercase()
            } else {
                filename == name
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write, sync::mpsc, time::Duration};

    #[test]
    fn observes_deletion_rename_recreation_and_atomic_replacement() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("review.md");
        fs::write(&path, "first").unwrap();
        let (sender, receiver) = mpsc::channel();
        let watched = path.clone();
        let _watcher = watch_file(&path, move || {
            let state = match fs::read_to_string(&watched) {
                Ok(text) => Some(Some(text)),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(None),
                Err(_) => None,
            };
            if let Some(state) = state {
                let _ = sender.send(state);
            }
        })
        .unwrap();
        let observed = |expected| {
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while receiver
                .recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
                .unwrap()
                .as_deref()
                != expected
            {}
        };

        let renamed = temp.path().join("renamed.md");
        fs::rename(&path, &renamed).unwrap();
        observed(None);
        assert!(!path.exists());

        fs::rename(&renamed, &path).unwrap();
        observed(Some("first"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "first");

        let mut replacement = tempfile::NamedTempFile::new_in(temp.path()).unwrap();
        replacement.write_all(b"second").unwrap();
        replacement.persist(&path).unwrap();
        observed(Some("second"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "second");

        fs::remove_file(&path).unwrap();
        observed(None);
        assert!(!path.exists());

        fs::write(&path, "third").unwrap();
        observed(Some("third"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "third");
    }
}
