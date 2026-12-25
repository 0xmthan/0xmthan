//! Commit times and private repos, which the contributions API leaves out.

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::json;

use super::client::{query, query_user};
use super::{LanguageName, Total};
use crate::Result;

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
          allTime: history(author: {id: $id}) { totalCount }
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
    /// All-time commits in the user's own private repos.
    pub private_commits: i64,
    pub private_threads: PrivateThreads,
}

/// Issues, pull requests and reviews in the user's own private repos, which the
/// contributions API leaves out.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivateThreads {
    pub issues: Found,
    pub issues_year: Found,
    pub pulls: Found,
    pub pulls_year: Found,
    pub reviews: Found,
    pub reviews_year: Found,
}

#[derive(Default, Deserialize)]
pub struct Found {
    #[serde(rename = "issueCount")]
    pub count: i64,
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
#[serde(rename_all = "camelCase")]
struct Target {
    /// Only asked for in private repos.
    all_time: Option<Total>,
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

    fn all_time(&self) -> i64 {
        let target = self
            .default_branch_ref
            .as_ref()
            .and_then(|b| b.target.as_ref());
        target
            .and_then(|t| t.all_time.as_ref())
            .map_or(0, |t| t.total_count)
    }
}

/// The contributions API only counts whole days, so the hours have to come from
/// the commits themselves.
pub fn fetch_extra(login: &str, token: &str, id: &str, since: &str) -> Result<Extra> {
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
    let mut private_commits = 0;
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
            private_commits += repo.commits.as_ref().map_or(0, CommittedRepo::all_time);
            repos.extend(repo.commits.take());
            private_repos.push(repo);
        }
        if !page_info.has_next_page {
            break;
        }
        after = page_info.end_cursor;
    }

    let private_threads = query(login, token, &threads_query(login, since), json!({}))
        .inspect_err(|err| eprintln!("leaving out private issues and pull requests: {err}"))
        .unwrap_or_default();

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
        private_commits,
        private_threads,
    })
}

/// Counts issues, pull requests and reviews in the user's own private repos. A
/// token without access to them finds nothing.
fn threads_query(login: &str, since: &str) -> String {
    let day = &since[..10];
    let kinds = [
        ("issues", format!("is:issue author:{login}")),
        ("pulls", format!("is:pr author:{login}")),
        (
            "reviews",
            format!("is:pr reviewed-by:{login} -author:{login}"),
        ),
    ];
    let fields: String = kinds
        .iter()
        .flat_map(|(name, what)| {
            let search = format!("{what} user:{login} is:private");
            [
                format!(r#"{name}: search(type: ISSUE, query: "{search}") {{ issueCount }} "#),
                format!(r#"{name}Year: search(type: ISSUE, query: "{search} created:>={day}") {{ issueCount }} "#),
            ]
        })
        .collect();
    format!("{{ {fields} }}")
}
