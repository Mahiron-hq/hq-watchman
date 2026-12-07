// SPDX-License-Identifier: GPL-3.0-or-later
//! CI notices from finished workflow runs.

use std::time::Duration;

use anyhow::Result;

use super::payload::CiRun;
use super::GithubApi;
use crate::app::App;
use crate::event::{Body, Event, Source};

/// Events to queue and the workflow state to store with them.
#[derive(Debug, Default)]
pub struct Plan {
    pub events: Vec<Event>,
    pub state: Option<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Notice {
    Failed,
    Recovered,
}

fn state_key(run: &CiRun) -> String {
    format!("ci:{}:{}:{}", run.repo_id, run.workflow_id, run.branch)
}

fn parse_state(v: &str) -> Option<(bool, u64, u64)> {
    let mut it = v.split(':');
    let failed = match it.next()? {
        "fail" => true,
        "ok" => false,
        _ => return None,
    };
    Some((failed, it.next()?.parse().ok()?, it.next()?.parse().ok()?))
}

/// What to send for a run on a tracked branch, given the stored state, and the state to keep.
fn decide(run: &CiRun, prev: Option<&str>) -> (Option<Notice>, Option<String>) {
    let prev = prev.and_then(parse_state);
    // Late deliveries of older runs must not overwrite the state of newer ones.
    let newer = prev.is_none_or(|(_, n, a)| (run.run_number, run.attempt) >= (n, a));
    let word = if run.failed { "fail" } else { "ok" };
    let state = newer.then(|| format!("{word}:{}:{}", run.run_number, run.attempt));
    let notice = if run.failed {
        Some(Notice::Failed)
    } else if newer && prev.is_some_and(|(failed, _, _)| failed) {
        Some(Notice::Recovered)
    } else {
        None
    };
    (notice, state)
}

fn event(run: &CiRun, tag: bool, jobs: Option<Vec<String>>) -> Event {
    let word = if run.failed { "fail" } else { "ok" };
    Event::new(
        Source::Github,
        format!("gh:ci:{}:{}:{word}", run.run_id, run.attempt),
        crate::now(),
        Body::CiRun {
            repo: run.repo.clone(),
            workflow: run.workflow.clone(),
            branch: run.branch.clone(),
            tag,
            trigger: run.trigger.clone(),
            sha: run.sha.clone(),
            commit: run.commit.clone(),
            attempt: run.attempt,
            failed: run.failed,
            conclusion: run.conclusion.clone(),
            jobs,
            url: run.url.clone(),
        },
    )
}

/// Works out the notice for a finished run. Runs off the default branch count only when they
/// ran for a tag, and only their failures are sent.
pub async fn plan(app: &App, api: &GithubApi, run: &CiRun) -> Result<Plan> {
    let Ok(installation) = u64::try_from(run.installation_id) else {
        return Ok(Plan::default());
    };
    let mut tag = false;
    let mut state = None;
    if run.on_default {
        let key = state_key(run);
        let prev = app.db.meta_get(&key).await?;
        let (notice, next) = decide(run, prev.as_deref());
        state = next.map(|v| (key, v));
        if notice.is_none() {
            return Ok(Plan {
                events: Vec::new(),
                state,
            });
        }
    } else {
        if !run.failed {
            return Ok(Plan::default());
        }
        match tokio::time::timeout(
            Duration::from_secs(15),
            api.is_tag(installation, &run.repo, &run.branch),
        )
        .await
        {
            Ok(Ok(true)) => tag = true,
            Ok(Ok(false)) => return Ok(Plan::default()),
            Ok(Err(e)) => {
                tracing::warn!(error = %e, "tag check failed, sending the CI notice anyway");
            }
            Err(_) => tracing::warn!("tag check timed out, sending the CI notice anyway"),
        }
    }
    let jobs = if run.failed {
        match tokio::time::timeout(
            Duration::from_secs(15),
            api.failed_jobs(installation, &run.repo, run.run_id, run.attempt),
        )
        .await
        {
            Ok(Ok(list)) => Some(list.into_iter().take(20).collect()),
            Ok(Err(e)) => {
                tracing::warn!(error = %e, "failed jobs not read");
                None
            }
            Err(_) => {
                tracing::warn!("failed jobs request timed out");
                None
            }
        }
    } else {
        None
    };
    Ok(Plan {
        events: vec![event(run, tag, jobs)],
        state,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(failed: bool, number: u64, attempt: u64) -> CiRun {
        CiRun {
            installation_id: 42,
            repo_id: 7,
            repo: "o/r".into(),
            workflow_id: 9,
            workflow: "CI".into(),
            branch: "main".into(),
            on_default: true,
            trigger: "schedule".into(),
            sha: "abcdef1".into(),
            commit: "Update deps".into(),
            run_id: 1000 + number,
            run_number: number,
            attempt,
            failed,
            conclusion: if failed { "failure" } else { "success" }.into(),
            url: "https://github.com/o/r/actions/runs/1".into(),
        }
    }

    #[test]
    fn failure_always_notifies() {
        assert_eq!(
            decide(&run(true, 5, 1), None),
            (Some(Notice::Failed), Some("fail:5:1".into()))
        );
        assert_eq!(
            decide(&run(true, 6, 1), Some("fail:5:1")),
            (Some(Notice::Failed), Some("fail:6:1".into()))
        );
        // A rerun that fails again is its own notice.
        assert_eq!(
            decide(&run(true, 6, 2), Some("fail:6:1")),
            (Some(Notice::Failed), Some("fail:6:2".into()))
        );
    }

    #[test]
    fn recovery_only_after_failure() {
        assert_eq!(
            decide(&run(false, 5, 1), None),
            (None, Some("ok:5:1".into()))
        );
        assert_eq!(
            decide(&run(false, 6, 1), Some("ok:5:1")),
            (None, Some("ok:6:1".into()))
        );
        assert_eq!(
            decide(&run(false, 6, 1), Some("fail:5:1")),
            (Some(Notice::Recovered), Some("ok:6:1".into()))
        );
        assert_eq!(
            decide(&run(false, 5, 2), Some("fail:5:1")),
            (Some(Notice::Recovered), Some("ok:5:2".into()))
        );
    }

    #[test]
    fn older_runs_keep_newer_state() {
        assert_eq!(decide(&run(false, 4, 1), Some("fail:5:1")), (None, None));
        assert_eq!(
            decide(&run(true, 4, 1), Some("ok:5:1")),
            (Some(Notice::Failed), None)
        );
    }

    #[test]
    fn bad_state_is_ignored() {
        assert_eq!(
            decide(&run(false, 5, 1), Some("garbage")),
            (None, Some("ok:5:1".into()))
        );
    }

    #[test]
    fn keys() {
        let r = run(true, 5, 2);
        assert_eq!(state_key(&r), "ci:7:9:main");
        assert_eq!(event(&r, false, None).dedup_key, "gh:ci:1005:2:fail");
    }
}
