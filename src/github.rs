//! The GitHub requests everything is derived from.

use std::collections::HashMap;
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use time::OffsetDateTime;

use crate::Result;

const API: &str = "https://api.github.com/graphql";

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
struct Response<T> {
    data: Option<T>,
    errors: Option<Value>,
}

#[derive(Deserialize)]
struct UserData<T> {
    user: Option<T>,
}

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

/// The user's commits on the default branch of every repo they committed to.
const COMMITS_QUERY: &str = "
query($login: String!, $id: ID!, $from: DateTime!, $since: GitTimestamp!) {
  user(login: $login) {
    contributionsCollection(from: $from) {
      commitContributionsByRepository(maxRepositories: 100) {
        repository {
          nameWithOwner
          defaultBranchRef { target { ... on Commit {
            history(first: 100, since: $since, author: {id: $id}) {
              pageInfo { hasNextPage endCursor }
              nodes { oid authoredDate }
            }
          } } }
        }
      }
    }
  }
}
";

/// The same for the user's own private repos, which the query above leaves out.
/// Without a token that can see them, the list is simply empty.
const PRIVATE_COMMITS_QUERY: &str = "
query($login: String!, $id: ID!, $since: GitTimestamp!, $after: String) {
  user(login: $login) {
    repositories(first: 50, after: $after, ownerAffiliations: OWNER, privacy: PRIVATE,
                 orderBy: {field: PUSHED_AT, direction: DESC}) {
      pageInfo { hasNextPage endCursor }
      nodes {
        nameWithOwner
        isFork
        pushedAt
        primaryLanguage { name }
        defaultBranchRef { target { ... on Commit {
          history(first: 100, since: $since, author: {id: $id}) {
            pageInfo { hasNextPage endCursor }
            nodes { oid authoredDate }
          }
        } } }
      }
    }
  }
}
";

/// The following pages of one repo from either query.
const MORE_COMMITS_QUERY: &str = "
query($owner: String!, $name: String!, $id: ID!, $since: GitTimestamp!, $after: String) {
  repository(owner: $owner, name: $name) {
    nameWithOwner
    defaultBranchRef { target { ... on Commit {
      history(first: 100, since: $since, author: {id: $id}, after: $after) {
        pageInfo { hasNextPage endCursor }
        nodes { oid authoredDate }
      }
    } } }
  }
}
";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Committed {
    contributions_collection: CommittedRepos,
}

#[derive(Deserialize)]
struct CommittedRepos {
    #[serde(rename = "commitContributionsByRepository")]
    repos: Vec<RepositoryData>,
}

#[derive(Deserialize)]
struct PrivateRepos {
    repositories: PrivatePage,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PrivatePage {
    page_info: PageInfo,
    nodes: Vec<PrivateRepo>,
}

/// One of the user's private repos. Only ever shown as part of a total.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivateRepo {
    pub is_fork: bool,
    pub pushed_at: Option<String>,
    #[serde(rename = "primaryLanguage")]
    pub language: Option<LanguageName>,
    #[serde(flatten)]
    commits: Option<CommittedRepo>,
}

/// What it takes going through every repo to find out.
pub struct Extra {
    /// When each commit was written, as ISO timestamps in UTC.
    pub commit_times: Vec<String>,
    pub private_repos: Vec<PrivateRepo>,
}

#[derive(Deserialize)]
struct RepositoryData {
    repository: Option<CommittedRepo>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommittedRepo {
    name_with_owner: String,
    default_branch_ref: Option<Branch>,
}

#[derive(Deserialize)]
struct Branch {
    target: Option<Target>,
}

#[derive(Deserialize)]
struct Target {
    history: History,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct History {
    page_info: PageInfo,
    nodes: Vec<Commit>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Commit {
    oid: String,
    authored_date: String,
}

impl CommittedRepo {
    fn history(self) -> Option<History> {
        Some(self.default_branch_ref?.target?.history)
    }
}

/// Fetches the trailing 365 days, plus the totals of every year so far. The
/// extras get their own token, as they may include private repos.
pub fn fetch(login: &str, token: &str, commits_token: &str) -> Result<User> {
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
            fetch_extra(login, commits_token, &user.id, &from)
                .inspect_err(|err| eprintln!("skipping languages and commit hours: {err}"))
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

/// The contributions API only counts whole days, so the hours have to come from
/// the commits themselves.
fn fetch_extra(login: &str, token: &str, id: &str, since: &str) -> Result<Extra> {
    let committed: Committed = query_user(
        login,
        token,
        COMMITS_QUERY,
        json!({ "login": login, "id": id, "from": since, "since": since }),
    )?;
    let mut repos: Vec<CommittedRepo> = committed
        .contributions_collection
        .repos
        .into_iter()
        .filter_map(|r| r.repository)
        .collect();

    let mut private_repos = Vec::new();
    let mut after = None;
    loop {
        let private: PrivateRepos = query_user(
            login,
            token,
            PRIVATE_COMMITS_QUERY,
            json!({ "login": login, "id": id, "since": since, "after": after }),
        )?;
        let PrivatePage { page_info, nodes } = private.repositories;
        for mut repo in nodes {
            repos.extend(repo.commits.take());
            private_repos.push(repo);
        }
        if !page_info.has_next_page {
            break;
        }
        after = page_info.end_cursor;
    }

    // The same commit can sit in several repos, so collect them by hash.
    let mut times = HashMap::new();
    for repo in repos {
        let full_name = repo.name_with_owner.clone();
        let (owner, name) = full_name.split_once('/').unwrap_or((login, &full_name));
        let mut page = repo.history();
        while let Some(History { page_info, nodes }) = page {
            times.extend(nodes.into_iter().map(|c| (c.oid, c.authored_date)));
            if !page_info.has_next_page {
                break;
            }
            let more: RepositoryData = query(
                login,
                token,
                MORE_COMMITS_QUERY,
                json!({
                    "owner": owner,
                    "name": name,
                    "id": id,
                    "since": since,
                    "after": page_info.end_cursor,
                }),
            )?;
            page = more.repository.and_then(CommittedRepo::history);
        }
    }
    Ok(Extra {
        commit_times: times.into_values().collect(),
        private_repos,
    })
}

/// Runs a query for one user and returns that user.
fn query_user<T: DeserializeOwned>(
    login: &str,
    token: &str,
    text: &str,
    variables: Value,
) -> Result<T> {
    let data: UserData<T> = query(login, token, text, variables)?;
    data.user
        .ok_or_else(|| format!("no such user: {login}").into())
}

/// Runs one GraphQL query and returns its data.
fn query<T: DeserializeOwned>(login: &str, token: &str, text: &str, variables: Value) -> Result<T> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .into();
    let response: Response<T> = agent
        .post(API)
        .header("Authorization", format!("bearer {token}"))
        .header("User-Agent", format!("{login}-profile-stats"))
        .send_json(json!({ "query": text, "variables": variables }))
        .map_err(|err| format!("github request failed: {err}"))?
        .body_mut()
        .read_json()?;

    if let Some(errors) = response.errors {
        return Err(format!("GraphQL errors: {errors}").into());
    }
    response
        .data
        .ok_or_else(|| "github returned no data".into())
}
