use std::path::Path;

use anyhow::{Context, Result};
use stashden_client::sync::watch::{DEFAULT_POLL, Status, watch};
use stashden_client::{Account, Debounce, Engine, Remote, Report};

pub async fn run(folder: &Path, watching: bool, remote: Remote, server: &str) -> Result<()> {
    let user = remote.me().await.context("reading the signed in account")?;
    let account = Account::new(server, user.id);
    let mut engine = Engine::open(folder, remote, &account).context("reading the sync state")?;
    if watching {
        keep_watching(engine).await
    } else {
        once(&mut engine).await
    }
}

async fn once(engine: &mut Engine<Remote>) -> Result<()> {
    let report = engine.sync_once().await.context("syncing the folder")?;
    print(&report);
    if report.failures.is_empty() {
        return Ok(());
    }
    anyhow::bail!("{} paths did not sync", report.failures.len())
}

async fn keep_watching(engine: Engine<Remote>) -> Result<()> {
    let session =
        watch(engine, Debounce::default(), DEFAULT_POLL).context("watching the folder")?;
    let mut status = session.subscribe();

    loop {
        tokio::select! {
            update = status.recv() => match update {
                Ok(update) => announce(&update),
                Err(_) => break,
            },
            result = tokio::signal::ctrl_c() => {
                result.context("waiting for an interrupt")?;
                break;
            }
        }
    }

    session.stop().await;
    Ok(())
}

fn announce(status: &Status) {
    for line in status_lines(status) {
        println!("{line}");
    }
}

fn status_lines(status: &Status) -> Vec<String> {
    match status {
        Status::Idle => vec!["watching".to_owned()],
        Status::Syncing => vec!["syncing".to_owned()],
        Status::Synced(report) => report_lines(report),
        Status::Failed { reason } => vec![format!("failed: {reason}")],
        Status::Paused => vec!["paused".to_owned()],
        Status::Stopped => vec!["stopped".to_owned()],
    }
}

fn print(report: &Report) {
    for line in report_lines(report) {
        println!("{line}");
    }
}

fn report_lines(report: &Report) -> Vec<String> {
    let mut lines = vec![format!(
        "{} up, {} down, {} deleted here, {} deleted on the server",
        report.uploaded, report.downloaded, report.deleted_locally, report.deleted_remotely
    )];
    lines.extend(
        report
            .conflicts
            .iter()
            .map(|path| format!("conflict: {path}, both copies kept")),
    );
    lines.extend(
        report.blocked.iter().map(|path| {
            format!("blocked: {path} is a file on one side and a directory on the other")
        }),
    );
    lines.extend(
        report
            .held
            .iter()
            .map(|path| format!("held: {path} was not changed on the server")),
    );
    lines.extend(
        report
            .unsupported
            .iter()
            .map(|unsupported| format!("not here: {} ({})", unsupported.path, unsupported.reason)),
    );
    lines.extend(report.skipped.iter().map(|path| format!("skipped: {path}")));
    lines.extend(
        report
            .failures
            .iter()
            .map(|failure| format!("failed: {} ({})", failure.path, failure.reason)),
    );
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use stashden_client::RelPath;
    use stashden_client::sync::engine::Failure;

    fn rel(path: &str) -> RelPath {
        RelPath::parse(path).expect("a valid path")
    }

    fn failure(path: &str, reason: &str) -> Failure {
        Failure {
            path: rel(path),
            reason: reason.to_owned(),
        }
    }

    #[test]
    fn a_quiet_report_is_one_line_of_counts() {
        assert_eq!(
            report_lines(&Report::default()),
            ["0 up, 0 down, 0 deleted here, 0 deleted on the server"]
        );
    }

    #[test]
    fn every_kind_of_trouble_gets_its_own_line_after_the_counts() {
        let report = Report {
            uploaded: 2,
            downloaded: 3,
            deleted_locally: 1,
            deleted_remotely: 4,
            conflicts: vec![rel("c.txt")],
            blocked: vec![rel("b")],
            held: vec![rel("h.txt")],
            unsupported: vec![failure("u.txt", "bad name")],
            skipped: vec!["s.txt".to_owned()],
            failures: vec![failure("f.txt", "offline")],
            ..Report::default()
        };
        assert_eq!(
            report_lines(&report),
            [
                "2 up, 3 down, 1 deleted here, 4 deleted on the server",
                "conflict: c.txt, both copies kept",
                "blocked: b is a file on one side and a directory on the other",
                "held: h.txt was not changed on the server",
                "not here: u.txt (bad name)",
                "skipped: s.txt",
                "failed: f.txt (offline)",
            ]
        );
    }

    #[test]
    fn each_status_reads_as_a_short_phrase() {
        let phrases: Vec<String> = [
            Status::Idle,
            Status::Syncing,
            Status::Paused,
            Status::Stopped,
            Status::Failed {
                reason: "offline".to_owned(),
            },
        ]
        .iter()
        .flat_map(status_lines)
        .collect();
        assert_eq!(
            phrases,
            [
                "watching",
                "syncing",
                "paused",
                "stopped",
                "failed: offline"
            ]
        );
    }

    #[test]
    fn a_finished_sync_prints_its_report() {
        let report = Report {
            uploaded: 1,
            ..Report::default()
        };
        assert_eq!(
            status_lines(&Status::Synced(report.clone())),
            report_lines(&report)
        );
    }
}
