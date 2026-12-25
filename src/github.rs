//! The one GraphQL request everything is derived from.

use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};
use time::OffsetDateTime;

use crate::Result;

const API: &str = "https://api.github.com/graphql";

const QUERY: &str = "
query($login: String!, $from: DateTime!, $to: DateTime!) {
  user(login: $login) {
    followers { totalCount }
    following { totalCount }
    contributionsCollection(from: $from, to: $to) {
      totalCommitContributions
      totalIssueContributions
      totalPullRequestContributions
      totalPullRequestReviewContributions
      contributionCalendar {
        totalContributions
        weeks { contributionDays { contributionCount date weekday } }
      }
    }
    repositories(first: 100, ownerAffiliations: OWNER, isFork: false,
                 privacy: PUBLIC) {
      nodes {
        name
        description
        stargazerCount
        languages(first: 12, orderBy: {field: SIZE, direction: DESC}) {
          edges { size node { name } }
        }
      }
    }
  }
}
";

#[derive(Deserialize)]
struct Response {
    data: Option<Data>,
    errors: Option<Value>,
}

#[derive(Deserialize)]
struct Data {
    user: Option<User>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub followers: Total,
    pub following: Total,
    pub contributions_collection: Contributions,
    pub repositories: Repositories,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Total {
    pub total_count: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Contributions {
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
    /// 0 is Sunday.
    pub weekday: usize,
}

#[derive(Deserialize)]
pub struct Repositories {
    pub nodes: Vec<Repo>,
}

#[derive(Deserialize)]
pub struct Repo {
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "stargazerCount")]
    pub stars: i64,
    languages: Option<Languages>,
}

impl Repo {
    /// Languages by size, largest first.
    pub fn languages(&self) -> &[Language] {
        self.languages.as_ref().map_or(&[], |l| &l.edges)
    }

    pub fn main_language(&self) -> Option<&str> {
        self.languages().first().map(|l| l.node.name.as_str())
    }
}

#[derive(Deserialize)]
struct Languages {
    edges: Vec<Language>,
}

#[derive(Deserialize)]
pub struct Language {
    pub size: i64,
    pub node: LanguageName,
}

#[derive(Deserialize)]
pub struct LanguageName {
    pub name: String,
}

/// Fetches the trailing 365 days.
pub fn fetch(login: &str, token: &str) -> Result<User> {
    let today = OffsetDateTime::now_utc().date();
    let start = today - time::Duration::days(364);

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .into();
    let response: Response = agent
        .post(API)
        .header("Authorization", format!("bearer {token}"))
        .header("User-Agent", format!("{login}-profile-stats"))
        .send_json(json!({
            "query": QUERY,
            "variables": {
                "login": login,
                "from": format!("{start}T00:00:00Z"),
                "to": format!("{today}T23:59:59Z"),
            },
        }))
        .map_err(|err| format!("github request failed: {err}"))?
        .body_mut()
        .read_json()?;

    if let Some(errors) = response.errors {
        return Err(format!("GraphQL errors: {errors}").into());
    }
    response
        .data
        .and_then(|d| d.user)
        .ok_or_else(|| format!("no such user: {login}").into())
}
