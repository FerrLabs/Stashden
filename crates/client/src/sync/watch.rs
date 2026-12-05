use std::future::pending;
use std::path::Path;
use std::time::{Duration, Instant};

use notify::{RecommendedWatcher, RecursiveMode, Watcher as _, recommended_watcher};
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, mpsc};
use tokio::task::JoinHandle;

use super::debounce::Debounce;
use super::engine::{Engine, Report, SyncError};
use super::state::is_state_file;
use super::transport::Transport;

const STATUS_BUFFER: usize = 64;
pub const DEFAULT_POLL: Duration = Duration::from_secs(60);
const PARTIAL_EXTENSIONS: [&str; 2] = ["stashpart", "roxypart"];
const STATE_TEMP_NAMES: [&str; 2] = [".stashden-sync.tmp", ".roxycloud-sync.tmp"];

#[derive(Debug, thiserror::Error)]
pub enum WatchError {
    #[error("watching the folder failed")]
    Notify(#[from] notify::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Command {
    SyncNow,
    Pause,
    Resume,
    Stop,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum Status {
    Idle,
    Syncing,
    Synced(Report),
    Failed { reason: String },
    Paused,
    Stopped,
}

pub struct Session {
    commands: mpsc::Sender<Command>,
    status: broadcast::Sender<Status>,
    task: JoinHandle<()>,
}

impl Session {
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<Status> {
        self.status.subscribe()
    }

    #[must_use]
    pub fn commands(&self) -> mpsc::Sender<Command> {
        self.commands.clone()
    }

    pub async fn send(&self, command: Command) {
        let _ = self.commands.send(command).await;
    }

    pub async fn stop(self) {
        self.send(Command::Stop).await;
        let _ = self.task.await;
    }
}

pub fn watch<T>(
    mut engine: Engine<T>,
    debounce: Debounce,
    poll: Duration,
) -> Result<Session, WatchError>
where
    T: Transport + Send + Sync + 'static,
{
    let root = engine.root().to_path_buf();
    let (changes_in, mut changes) = mpsc::unbounded_channel();
    let mut watcher: RecommendedWatcher = recommended_watcher(move |event| {
        if let Ok(event) = event
            && interesting(&event)
        {
            let _ = changes_in.send(());
        }
    })?;
    watcher.watch(&root, RecursiveMode::Recursive)?;

    let (commands, mut inbox) = mpsc::channel(STATUS_BUFFER);
    let (status, _) = broadcast::channel(STATUS_BUFFER);
    let announce = status.clone();

    let task = tokio::spawn(async move {
        let _watcher = watcher;
        let mut debounce = debounce;
        let mut paused = false;
        let mut next_poll = tokio::time::Instant::now();
        let _ = announce.send(Status::Idle);

        loop {
            let deadline = if paused {
                None
            } else {
                Some(
                    debounce
                        .deadline()
                        .map(tokio::time::Instant::from_std)
                        .map_or(next_poll, |local| local.min(next_poll)),
                )
            };

            let due = tokio::select! {
                command = inbox.recv() => match command {
                    None | Some(Command::Stop) => break,
                    Some(Command::Pause) => {
                        paused = true;
                        let _ = announce.send(Status::Paused);
                        false
                    }
                    Some(Command::Resume) => {
                        paused = false;
                        let _ = announce.send(Status::Idle);
                        debounce.is_pending() || next_poll <= tokio::time::Instant::now()
                    }
                    Some(Command::SyncNow) => true,
                },
                change = changes.recv() => {
                    if change.is_none() {
                        break;
                    }
                    debounce.touched(Instant::now());
                    false
                }
                () = wait_until(deadline) => true,
            };

            if !due || paused {
                continue;
            }

            debounce.taken();
            next_poll = tokio::time::Instant::now() + poll;
            let _ = announce.send(Status::Syncing);
            let _ = announce.send(match engine.sync_once().await {
                Ok(report) => Status::Synced(report),
                Err(error) => Status::Failed {
                    reason: describe(&error),
                },
            });
        }

        let _ = announce.send(Status::Stopped);
    });

    Ok(Session {
        commands,
        status,
        task,
    })
}

async fn wait_until(deadline: Option<tokio::time::Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline).await,
        None => pending().await,
    }
}

fn interesting(event: &notify::Event) -> bool {
    event.paths.iter().any(|path| !is_ours(path))
}

fn is_ours(path: &Path) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    let extension = path.extension().and_then(|extension| extension.to_str());
    name.is_some_and(|name| is_state_file(name) || STATE_TEMP_NAMES.contains(&name))
        || extension.is_some_and(|extension| PARTIAL_EXTENSIONS.contains(&extension))
}

fn describe(error: &SyncError) -> String {
    let mut message = error.to_string();
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        message.push_str(": ");
        message.push_str(&cause.to_string());
        source = cause.source();
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn event(path: &str) -> notify::Event {
        notify::Event {
            kind: notify::EventKind::Any,
            paths: vec![PathBuf::from(path)],
            attrs: notify::event::EventAttributes::default(),
        }
    }

    #[test]
    fn the_state_file_does_not_trigger_another_run() {
        assert!(!interesting(&event("/folder/.stashden-sync.json")));
        assert!(!interesting(&event("/folder/.stashden-sync.tmp")));
    }

    #[test]
    fn the_state_file_an_older_version_left_does_not_trigger_a_run_either() {
        assert!(!interesting(&event("/folder/.roxycloud-sync.json")));
        assert!(!interesting(&event("/folder/.roxycloud-sync.tmp")));
        assert!(!interesting(&event("/folder/photos/x.jpg.roxypart")));
    }

    #[test]
    fn a_partial_download_does_not_trigger_another_run() {
        assert!(!interesting(&event("/folder/photos/x.jpg.stashpart")));
    }

    #[test]
    fn an_ordinary_write_triggers_a_run() {
        assert!(interesting(&event("/folder/photos/x.jpg")));
    }

    #[test]
    fn a_failure_is_described_with_every_cause_in_its_chain() {
        let error = SyncError::Local {
            action: "reading",
            path: PathBuf::from("/folder/a.txt"),
            source: std::io::Error::other("disk is gone"),
        };
        assert_eq!(describe(&error), "reading /folder/a.txt: disk is gone");

        let listing = SyncError::Transport(Box::new(std::io::Error::other("offline")));
        assert_eq!(describe(&listing), "listing the other side failed: offline");
    }

    #[test]
    fn only_the_state_and_partial_names_are_ours() {
        assert!(is_ours(Path::new("/folder/.stashden-sync.json")));
        assert!(is_ours(Path::new("/folder/a.stashpart")));
        assert!(!is_ours(Path::new("/folder/stashpart")));
        assert!(!is_ours(Path::new("/folder/notes.txt")));
        assert!(!is_ours(Path::new("/")));
    }

    struct Offline;

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "a fake that stands in for the network is clearer sharing the trait's own shape"
    )]
    impl Transport for Offline {
        type Error = std::io::Error;

        async fn snapshot(&self) -> Result<super::super::snapshot::Snapshot, Self::Error> {
            Err(std::io::Error::other("offline"))
        }

        async fn download_to(
            &self,
            _: &super::super::path::RelPath,
            _: &Path,
        ) -> Result<(), Self::Error> {
            Err(std::io::Error::other("offline"))
        }

        async fn upload_from(
            &self,
            _: &super::super::path::RelPath,
            _: &Path,
            _: &super::super::transport::Expect,
        ) -> Result<(), Self::Error> {
            Err(std::io::Error::other("offline"))
        }

        async fn remove(&self, _: &super::super::path::RelPath) -> Result<(), Self::Error> {
            Err(std::io::Error::other("offline"))
        }

        async fn create_directory(
            &self,
            _: &super::super::path::RelPath,
        ) -> Result<(), Self::Error> {
            Err(std::io::Error::other("offline"))
        }

        async fn held(&self) -> Result<super::super::held::Held, Self::Error> {
            Err(std::io::Error::other("offline"))
        }
    }

    async fn next_matching(
        status: &mut broadcast::Receiver<Status>,
        wanted: impl Fn(&Status) -> bool,
    ) -> Status {
        loop {
            let update = tokio::time::timeout(Duration::from_secs(10), status.recv())
                .await
                .expect("a status arrives in time")
                .expect("the channel stays open");
            if wanted(&update) {
                return update;
            }
        }
    }

    #[tokio::test]
    async fn a_failing_sync_is_reported_as_failed_with_the_cause_and_the_watcher_keeps_running() {
        let root =
            std::env::temp_dir().join(format!("stashden-watch-offline-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("root");
        let account = super::super::account::Account::new(
            "https://files.example.com",
            uuid::Uuid::from_u128(1),
        );
        let engine = Engine::open(&root, Offline, &account).expect("engine");

        let session = watch(engine, Debounce::default(), DEFAULT_POLL).expect("watching");
        let mut status = session.subscribe();
        let commands = session.commands();
        commands.send(Command::SyncNow).await.expect("sent");

        let failed = next_matching(&mut status, |s| matches!(s, Status::Failed { .. })).await;
        assert_eq!(
            failed,
            Status::Failed {
                reason: "listing the other side failed: offline".to_owned()
            }
        );

        commands.send(Command::Pause).await.expect("sent");
        commands.send(Command::SyncNow).await.expect("sent");
        commands.send(Command::Resume).await.expect("sent");
        let mut between = Vec::new();
        loop {
            let update = next_matching(&mut status, |_| true).await;
            let resumed = update == Status::Idle;
            between.push(update);
            if resumed {
                break;
            }
        }
        assert_eq!(
            between,
            [Status::Paused, Status::Idle],
            "a sync asked for while paused does not run"
        );

        session.stop().await;
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_event_touching_both_is_still_worth_a_run() {
        let mut both = event("/folder/.stashden-sync.json");
        both.paths.push(PathBuf::from("/folder/a.txt"));
        assert!(interesting(&both));
    }
}
