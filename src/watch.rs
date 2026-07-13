// 파일 변경 감시. 대상 파일이 바뀌면 Reload 이벤트를 보낸다.
use crate::UserEvent;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use tao::event_loop::EventLoopProxy;

pub fn start(file: &Path, proxy: EventLoopProxy<UserEvent>) -> Option<RecommendedWatcher> {
    let dir = file.parent()?.to_path_buf();
    let target_name = file.file_name()?.to_os_string();

    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if let Ok(ev) = res {
            let matched = ev
                .paths
                .iter()
                .any(|p| p.file_name() == Some(target_name.as_os_str()));
            if matched && matches!(ev.kind, EventKind::Modify(_) | EventKind::Create(_)) {
                let _ = proxy.send_event(UserEvent::Reload);
            }
        }
    })
    .ok()?;

    watcher.watch(&dir, RecursiveMode::NonRecursive).ok()?;
    Some(watcher)
}
