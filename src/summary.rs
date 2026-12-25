//! Everything the graphics draw, derived from one API response.

use std::cmp::Reverse;
use std::collections::HashMap;

use time::{Date, Duration, Month, OffsetDateTime};

use crate::github::{Contributions, Day, PrivateRepo, Repo, RepoCommits, User};

/// Istanbul, all year round: Turkey has no daylight saving time.
const UTC_OFFSET: i64 = 3;

/// How many repos each list shows.
const LISTED: usize = 6;

pub struct Lang {
    pub name: String,
    /// Repos it is the main language of.
    pub repos: i64,
}

/// Contributions in one calendar month.
pub struct MonthTotal {
    /// As in "jan".
    pub name: String,
    pub total: i64,
}

/// One kind of contribution, over the last year and since the beginning.
pub struct Activity {
    pub name: &'static str,
    pub year: i64,
    pub all_time: i64,
}

/// Commits in each hour of the day over some period.
pub struct Hours {
    pub name: &'static str,
    pub counts: [i64; 24],
}

pub struct RepoStat {
    pub name: String,
    pub stars: i64,
    pub lang: Option<String>,
    /// The description on one line, if there is one.
    pub about: Option<String>,
    /// Days since the last push.
    pub idle: Option<i64>,
}

pub struct Summary {
    pub total: i64,
    pub total_all_time: i64,
    pub active: usize,
    pub best_week: i64,
    /// The last twelve calendar months, this one included, oldest first.
    pub monthly: Vec<MonthTotal>,
    /// Whether it is winter.
    pub winter: bool,
    /// Runs of consecutive days with at least one contribution.
    pub streak: usize,
    pub longest_streak: usize,
    /// Every main language, most repos first. None if private repos could not be
    /// fetched, rather than a total that jumps around.
    pub langs: Option<Vec<Lang>>,
    pub top_repos: Vec<RepoStat>,
    pub recent_repos: Vec<RepoStat>,
    pub activity: [Activity; 4],
    /// None if the commit times could not be fetched.
    pub hours: Option<[Hours; 3]>,
    pub followers: i64,
    pub following: i64,
    pub stars: i64,
}

impl Summary {
    pub fn new(login: &str, user: User) -> Self {
        let today = OffsetDateTime::now_utc().date();
        let activity = activity(&user.contributions_collection, &user.years);
        let total_all_time = user
            .years
            .iter()
            .map(|y| y.contribution_calendar.total_contributions)
            .sum();
        let calendar = user.contributions_collection.contribution_calendar;
        let repos = user.repositories.nodes;
        let (langs, hours) = user
            .extra
            .map(|extra| {
                let committed = &user.contributions_collection.by_repo;
                (
                    languages(&repos, committed, &extra.private_repos, login),
                    hours(&extra.commit_times, today),
                )
            })
            .unzip();

        let weeks: Vec<Vec<Day>> = calendar
            .weeks
            .into_iter()
            .map(|w| w.contribution_days)
            .collect();
        let days: Vec<&Day> = weeks.iter().flatten().collect();

        let weekly = full_weeks(&weeks, &today.to_string());
        let (streak, longest_streak) = streaks(&days);

        Summary {
            total: calendar.total_contributions,
            total_all_time,
            active: days.iter().filter(|d| d.count > 0).count(),
            best_week: weekly.iter().copied().max().unwrap_or(0),
            monthly: monthly(&days),
            winter: matches!(
                today.month(),
                Month::December | Month::January | Month::February
            ),
            streak,
            longest_streak,
            langs,
            top_repos: top_repos(&repos, today),
            recent_repos: recent_repos(&repos, login, today),
            activity,
            hours,
            followers: user.followers.total_count,
            following: user.following.total_count,
            stars: repos.iter().map(|r| r.stars).sum(),
        }
    }
}

/// The lengths of the current and longest runs. A zero on the final day does not break the
/// current streak, since the day isn't over yet. Any earlier zero does.
fn streaks(days: &[&Day]) -> (usize, usize) {
    let tail = match days {
        [rest @ .., last] if last.count == 0 => rest,
        _ => days,
    };
    let current = tail.iter().rev().take_while(|d| d.count > 0).count();
    let longest = days.split(|d| d.count == 0).map(<[_]>::len).max();
    (current, longest.unwrap_or(0))
}

fn monthly(days: &[&Day]) -> Vec<MonthTotal> {
    let months: Vec<MonthTotal> = days
        .chunk_by(|a, b| a.date.get(..7) == b.date.get(..7))
        .filter_map(|month| {
            let name = parse_date(&month[0].date)?.month().to_string();
            Some(MonthTotal {
                name: name[..3].to_lowercase(),
                total: month.iter().map(|d| d.count).sum(),
            })
        })
        .collect();
    // A year of days starts partway through a thirteenth month.
    let extra = months.len().saturating_sub(12);
    months.into_iter().skip(extra).collect()
}

/// Totals for the complete weeks that ended before today.
fn full_weeks(weeks: &[Vec<Day>], today: &str) -> Vec<i64> {
    weeks
        .iter()
        .filter(|w| w.len() == 7 && w[6].date.as_str() < today)
        .map(|w| w.iter().map(|d| d.count).sum())
        .collect()
}

/// Main languages by number of repos, ties by which was pushed to last. Covers
/// the user's own repos, plus the public ones of other people and orgs that they
/// put more than a stray fix into.
fn languages(
    repos: &[Repo],
    committed: &[RepoCommits],
    private: &[PrivateRepo],
    login: &str,
) -> Vec<Lang> {
    const MIN_COMMITS: i64 = 3;
    /// What GitHub calls a language but nobody would.
    const SKIPPED: [&str; 1] = ["Dockerfile"];

    let owned = repos.iter().map(|r| (&r.language, &r.pushed_at));
    let private = private
        .iter()
        .filter(|r| !r.is_fork)
        .map(|r| (&r.language, &r.pushed_at));
    let elsewhere = committed
        .iter()
        .filter(|c| c.commits.total_count >= MIN_COMMITS)
        .map(|c| &c.repository)
        .filter(|r| !r.is_private && !r.is_fork && !r.owner.login.eq_ignore_ascii_case(login))
        .map(|r| (&r.language, &r.pushed_at));

    let mut found: HashMap<&str, (i64, Option<&str>)> = HashMap::new();
    for (language, pushed_at) in owned.chain(private).chain(elsewhere) {
        let Some(language) = language else { continue };
        if SKIPPED.contains(&language.name.as_str()) {
            continue;
        }
        let (count, last_push) = found.entry(&language.name).or_default();
        *count += 1;
        *last_push = (*last_push).max(pushed_at.as_deref());
    }
    let mut langs: Vec<_> = found.into_iter().collect();
    langs.sort_by_key(|&(name, rank)| (Reverse(rank), name));
    langs
        .into_iter()
        .map(|(name, (repos, _))| Lang {
            name: name.into(),
            repos,
        })
        .collect()
}

/// The most starred repos, ties by name.
fn top_repos(repos: &[Repo], today: Date) -> Vec<RepoStat> {
    let mut rows: Vec<&Repo> = repos.iter().collect();
    rows.sort_by_key(|r| (Reverse(r.stars), r.name.as_str()));
    listed(&rows, today)
}

/// The last pushed to, minus the profile repo, which the bot touches daily.
fn recent_repos(repos: &[Repo], login: &str, today: Date) -> Vec<RepoStat> {
    let mut rows: Vec<&Repo> = repos
        .iter()
        .filter(|r| r.pushed_at.is_some() && !r.name.eq_ignore_ascii_case(login))
        .collect();
    rows.sort_by_key(|r| Reverse(r.pushed_at.as_deref()));
    listed(&rows, today)
}

fn listed(repos: &[&Repo], today: Date) -> Vec<RepoStat> {
    repos
        .iter()
        .take(LISTED)
        .map(|r| RepoStat {
            name: r.name.clone(),
            stars: r.stars,
            lang: r.language.as_ref().map(|l| l.name.to_lowercase()),
            about: r
                .description
                .as_deref()
                .map(|d| d.split_whitespace().collect::<Vec<_>>().join(" "))
                .filter(|d| !d.is_empty()),
            idle: r
                .pushed_at
                .as_deref()
                .and_then(parse_date)
                .map(|d| (today - d).whole_days()),
        })
        .collect()
}

/// The date of an ISO timestamp.
fn parse_date(iso: &str) -> Option<Date> {
    let mut parts = iso.get(..10)?.split('-');
    let year = parts.next()?.parse().ok()?;
    let month: u8 = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    Date::from_calendar_date(year, Month::try_from(month).ok()?, day).ok()
}

fn activity(year: &Contributions, years: &[Contributions]) -> [Activity; 4] {
    type Kind = (&'static str, fn(&Contributions) -> i64);
    let kinds: [Kind; 4] = [
        ("commits", |c| c.total_commit_contributions),
        ("issues", |c| c.total_issue_contributions),
        ("pull requests", |c| c.total_pull_request_contributions),
        ("reviews", |c| c.total_pull_request_review_contributions),
    ];
    kinds.map(|(name, count)| Activity {
        name,
        year: count(year),
        all_time: years.iter().map(count).sum(),
    })
}

fn hours(times: &[String], today: Date) -> [Hours; 3] {
    let commits: Vec<(i64, usize)> = times
        .iter()
        .filter_map(|t| {
            let utc: i64 = t.get(11..13)?.parse().ok()?;
            let local = utc + UTC_OFFSET;
            let date = parse_date(t)? + Duration::days(local.div_euclid(24));
            Some(((today - date).whole_days(), local.rem_euclid(24) as usize))
        })
        .collect();
    [
        ("last 7 days", 7),
        ("last 3 months", 91),
        ("last year", 365),
    ]
    .map(|(name, days)| {
        let mut counts = [0; 24];
        for &(age, hour) in &commits {
            if age < days {
                counts[hour] += 1;
            }
        }
        Hours { name, counts }
    })
}
