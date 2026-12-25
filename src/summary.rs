//! Everything the graphics draw, derived from one API response.

use std::cmp::Reverse;
use std::collections::HashMap;

use time::OffsetDateTime;

use crate::github::{Contributions, Day, Repo, User};

/// A run of consecutive days with at least one contribution.
#[derive(Clone, Default)]
pub struct Streak {
    pub length: usize,
    pub start: String,
    pub end: String,
}

impl Streak {
    fn of(run: &[&Day]) -> Self {
        match (run.first(), run.last()) {
            (Some(first), Some(last)) => Streak {
                length: run.len(),
                start: first.date.clone(),
                end: last.date.clone(),
            },
            _ => Streak::default(),
        }
    }
}

pub struct Count {
    pub name: String,
    pub value: i64,
}

pub struct RepoStat {
    pub name: String,
    pub stars: i64,
    pub lang: Option<String>,
    /// The description on one line, if there is one.
    pub about: Option<String>,
}

pub struct Summary {
    pub total: i64,
    pub active: usize,
    pub best_week: i64,
    pub weekly: Vec<i64>,
    /// Every day, partial weeks included, because the year heatmap should
    /// still show today. Only the sparkline drops the unfinished weeks.
    pub weeks: Vec<Vec<Day>>,
    pub current: Streak,
    pub longest: Streak,
    pub by_size: Vec<Count>,
    pub by_repo: Vec<Count>,
    pub top_repos: Vec<RepoStat>,
    pub activity: Vec<Count>,
    /// Monday first.
    pub by_weekday: [i64; 7],
    pub followers: i64,
    pub following: i64,
    pub stars: i64,
}

impl Summary {
    pub fn new(user: User) -> Self {
        let activity = activity(&user.contributions_collection);
        let calendar = user.contributions_collection.contribution_calendar;
        let repos = user.repositories.nodes;

        let weeks: Vec<Vec<Day>> = calendar
            .weeks
            .into_iter()
            .map(|w| w.contribution_days)
            .collect();
        let days: Vec<&Day> = weeks.iter().flatten().collect();

        let today = OffsetDateTime::now_utc().date().to_string();
        let weekly = full_weeks(&weeks, &today);
        let (current, longest) = streaks(&days);
        let (by_size, by_repo) = languages(&repos);

        let mut by_weekday = [0; 7];
        for d in &days {
            by_weekday[(d.weekday + 6) % 7] += d.count;
        }

        Summary {
            total: calendar.total_contributions,
            active: days.iter().filter(|d| d.count > 0).count(),
            best_week: weekly.iter().copied().max().unwrap_or(0),
            weekly,
            current,
            longest,
            by_size,
            by_repo,
            top_repos: top_repos(&repos, 6),
            activity,
            by_weekday,
            followers: user.followers.total_count,
            following: user.following.total_count,
            stars: repos.iter().map(|r| r.stars).sum(),
            weeks,
        }
    }
}

/// The current and longest runs. A zero on the final day does not break the
/// current streak, since the day isn't over yet. Any earlier zero does.
fn streaks(days: &[&Day]) -> (Streak, Streak) {
    let mut longest: &[&Day] = &[];
    for run in days.split(|d| d.count == 0) {
        if run.len() > longest.len() {
            longest = run;
        }
    }

    let tail = match days {
        [rest @ .., last] if last.count == 0 => rest,
        _ => days,
    };
    let current = tail.rsplit(|d| d.count == 0).next().unwrap_or(&[]);

    (Streak::of(current), Streak::of(longest))
}

/// Totals for the complete weeks that ended before today.
fn full_weeks(weeks: &[Vec<Day>], today: &str) -> Vec<i64> {
    weeks
        .iter()
        .filter(|w| w.len() == 7 && w[6].date.as_str() < today)
        .map(|w| w.iter().map(|d| d.count).sum())
        .collect()
}

/// Top five by count, ties by name so runs never reshuffle.
fn rank(counts: HashMap<&str, i64>) -> Vec<Count> {
    let mut out: Vec<_> = counts.into_iter().collect();
    out.sort_by_key(|&(name, value)| (Reverse(value), name));
    out.truncate(5);
    out.into_iter()
        .map(|(name, value)| Count {
            name: name.into(),
            value,
        })
        .collect()
}

fn languages(repos: &[Repo]) -> (Vec<Count>, Vec<Count>) {
    let (mut sizes, mut counts) = (HashMap::new(), HashMap::new());
    for repo in repos {
        for l in repo.languages() {
            *sizes.entry(l.node.name.as_str()).or_default() += l.size;
        }
        if let Some(lang) = repo.main_language() {
            *counts.entry(lang).or_default() += 1;
        }
    }
    (rank(sizes), rank(counts))
}

fn top_repos(repos: &[Repo], n: usize) -> Vec<RepoStat> {
    let mut rows: Vec<&Repo> = repos.iter().collect();
    rows.sort_by_key(|r| (Reverse(r.stars), r.name.as_str()));
    rows.into_iter()
        .take(n)
        .map(|r| RepoStat {
            name: r.name.clone(),
            stars: r.stars,
            lang: r.main_language().map(str::to_lowercase),
            about: r
                .description
                .as_deref()
                .map(|d| d.split_whitespace().collect::<Vec<_>>().join(" "))
                .filter(|d| !d.is_empty()),
        })
        .collect()
}

/// The four kinds, high to low. The sort is stable, so equal counts keep the
/// order declared here.
fn activity(c: &Contributions) -> Vec<Count> {
    let mut rows = [
        ("commits", c.total_commit_contributions),
        ("pull requests", c.total_pull_request_contributions),
        ("reviews", c.total_pull_request_review_contributions),
        ("issues", c.total_issue_contributions),
    ]
    .map(|(name, value)| Count {
        name: name.into(),
        value,
    });
    rows.sort_by_key(|r| Reverse(r.value));
    rows.into()
}
