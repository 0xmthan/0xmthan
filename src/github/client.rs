//! Sends GraphQL queries to GitHub.

use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::Result;

const API: &str = "https://api.github.com/graphql";

#[derive(Deserialize)]
struct Response<T> {
    data: Option<T>,
    errors: Option<Value>,
}

#[derive(Deserialize)]
struct UserData<T> {
    user: Option<T>,
}

/// Runs a query for one user and returns that user.
pub fn query_user<T: DeserializeOwned>(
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
pub fn query<T: DeserializeOwned>(
    login: &str,
    token: &str,
    text: &str,
    variables: Value,
) -> Result<T> {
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
