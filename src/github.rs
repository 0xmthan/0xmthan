//! The GitHub requests everything is derived from.

mod client;
mod extra;

use std::collections::HashMap;
use std::thread;

use serde::Deserialize;
use serde_json::json;
use time::OffsetDateTime;

use crate::Result;
use client::query_user;
use extra::fetch_extra;
pub use extra::{Extra, PrivateRepo};

const QUERY: &str = "
query($login: String!, $from: DateTime!, $to: DateTime!) {
  user(login: $login) {
    id
    followers { totalCount }
    following { totalCount }
    contributionsCollection(from: $from, to: $to) {
      contributionYears
      commitContributionsByRepository(maxRepositories: 100) {
        contributions { totalCount }
        repository { isPrivate isFork pushedAt owner { login } primaryLanguage { name } }
      }
      totalCommitContributions
      totalIssueContributions
      totalPullRequestContributions
      totalPullRequestReviewContributions
      contributionCalendar {
        totalContributions
        weeks { contributionDays { contributionCount date } }
      }
    }
    repositories(first: 100, ownerAffiliations: OWNER, isFork: false,
                 privacy: PUBLIC) {
      nodes {
        name
        description
        pushedAt
        stargazerCount
        primaryLanguage { name }
      }
    }
  }
}
";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    id: String,
    pub followers: Total,
    pub following: Total,
    pub contributions_collection: Contributions,
    pub repositories: Repositories,
    /// One entry per calendar year since the account was made.
    #[serde(skip)]
    pub years: Vec<Contributions>,
    /// None if it could not be fetched.
    #[serde(skip)]
    pub extra: Option<Extra>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Total {
    pub total_count: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Contributions {
    #[serde(default)]
    contribution_years: Vec<i32>,
    #[serde(default, rename = "commitContributionsByRepository")]
    pub by_repo: Vec<RepoCommits>,
    pub total_commit_contributions: i64,
    pub total_issue_contributions: i64,
    pub total_pull_request_contributions: i64,
    pub total_pull_request_review_contributions: i64,
    pub contribution_calendar: Calendar,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Calendar {
    pub total_contributions: i64,
    #[serde(default)]
    pub weeks: Vec<Week>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Week {
    pub contribution_days: Vec<Day>,
}

#[derive(Deserialize)]
pub struct Day {
    #[serde(rename = "contributionCount")]
    pub count: i64,
    pub date: String,
}

#[derive(Deserialize)]
pub struct Repositories {
    pub nodes: Vec<Repo>,
}

#[derive(Deserialize)]
pub struct Repo {
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "pushedAt")]
    pub pushed_at: Option<String>,
    #[serde(rename = "stargazerCount")]
    pub stars: i64,
    #[serde(rename = "primaryLanguage")]
    pub language: Option<LanguageName>,
}

/// How much the user committed to one repo, theirs or not.
#[derive(Deserialize)]
pub struct RepoCommits {
    #[serde(rename = "contributions")]
    pub commits: Total,
    pub repository: AnyRepo,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnyRepo {
    pub is_private: bool,
    pub is_fork: bool,
    pub pushed_at: Option<String>,
    pub owner: Owner,
    #[serde(rename = "primaryLanguage")]
    pub language: Option<LanguageName>,
}

#[derive(Deserialize)]
pub struct Owner {
    pub login: String,
}

#[derive(Deserialize)]
pub struct LanguageName {
    pub name: String,
}

/// Fetches the trailing 365 days, plus the totals of every year so far. The
/// extras need a token that can read private repos.
pub fn fetch(login: &str, token: &str, commits_token: Option<&str>) -> Result<User> {
    let today = OffsetDateTime::now_utc().date();
    let start = today - time::Duration::days(364);
    let from = format!("{start}T00:00:00Z");
    let mut user: User = query_user(
        login,
        token,
        QUERY,
        json!({ "login": login, "from": from, "to": format!("{today}T23:59:59Z") }),
    )?;

    let (years, extra) = thread::scope(|scope| {
        let extra = scope.spawn(|| {
            // Not worth losing the other graphics over.
            commits_token
                .ok_or_else(|| "COMMITS_TOKEN is not set".into())
                .and_then(|token| fetch_extra(login, token, &user.id, &from))
                .inspect_err(|err| eprintln!("skipping activity, languages and hours: {err}"))
                .ok()
        });
        let years = all_years(
            login,
            token,
            &user.contributions_collection.contribution_years,
        );
        (years, extra.join().unwrap_or(None))
    });
    user.years = years?;
    user.extra = extra;
    Ok(user)
}

fn all_years(login: &str, token: &str, years: &[i32]) -> Result<Vec<Contributions>> {
    if years.is_empty() {
        return Ok(Vec::new());
    }
    let by_year: HashMap<String, Contributions> =
        query_user(login, token, &years_query(years), json!({ "login": login }))?;
    Ok(by_year.into_values().collect())
}

/// A contributionsCollection spans a year at most, so all time takes one each.
fn years_query(years: &[i32]) -> String {
    let fields: String = years
        .iter()
        .map(|y| {
            format!(
                r#"y{y}: contributionsCollection(from: "{y}-01-01T00:00:00Z", to: "{y}-12-31T23:59:59Z") {{
  totalCommitContributions
  totalIssueContributions
  totalPullRequestContributions
  totalPullRequestReviewContributions
  contributionCalendar {{ totalContributions }}
}}
"#
            )
        })
        .collect();
    format!("query($login: String!) {{ user(login: $login) {{ {fields} }} }}")
}
