use trilith::prelude::*;

pub const QUERY: &str = "{
  requested: search(query: \"is:pr is:open archived:false review-requested:@me\", type: ISSUE, first: 40) { nodes { ...pr } }
  reviewed: search(query: \"is:pr is:open archived:false reviewed-by:@me -author:@me\", type: ISSUE, first: 40) { nodes { ...pr } }
}
fragment pr on PullRequest {
  id number title url isDraft updatedAt additions deletions headRefOid
  repository { name }
  reviews(last: 50) { nodes { viewerDidAuthor state commit { oid } } }
  commits(last: 50) { nodes { commit { oid statusCheckRollup { state } } } }
}";

#[derive(Serialize)]
pub struct Query {
    pub query: &'static str,
}

#[derive(Deserialize)]
pub struct Answer {
    data: Option<Searches>,
}

#[derive(Deserialize)]
struct Searches {
    requested: Nodes<Node>,
    reviewed: Nodes<Node>,
}

#[derive(Deserialize)]
struct Nodes<T> {
    nodes: Vec<T>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Node {
    id: String,
    number: u64,
    title: String,
    url: String,
    is_draft: bool,
    updated_at: String,
    additions: u64,
    deletions: u64,
    head_ref_oid: String,
    repository: Repository,
    reviews: Nodes<Review>,
    commits: Nodes<Pushed>,
}

#[derive(Deserialize)]
struct Repository {
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Review {
    viewer_did_author: bool,
    state: String,
    commit: Option<Commit>,
}

#[derive(Deserialize)]
struct Pushed {
    commit: Commit,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Commit {
    oid: String,
    status_check_rollup: Option<Checked>,
}

#[derive(Deserialize)]
struct Checked {
    state: String,
}

#[derive(Clone, Copy, PartialEq, Serialize)]
pub enum Why {
    /// Never reviewed by you.
    Asked,
    AskedAgain,
    /// There are commits you haven't seen.
    Updated,
}

#[derive(Clone, Copy, Serialize)]
pub enum Checks {
    None,
    Running,
    Passed,
    Failed,
}

#[derive(Serialize)]
pub struct Pull {
    pub number: u64,
    pub title: String,
    pub url: String,
    pub repository: String,
    pub draft: bool,
    /// Seconds since 1970.
    pub updated: i64,
    pub additions: u64,
    pub deletions: u64,
    pub why: Why,
    pub checks: Checks,
    /// Commits since your review, 0 if that can't be told.
    pub new_commits: usize,
}

pub fn pulls(answer: Answer) -> Result<Vec<Pull>> {
    let Searches {
        requested,
        reviewed,
    } = answer.data.context("GitHub sent no data")?;
    let known: Vec<String> = requested.nodes.iter().map(|node| node.id.clone()).collect();
    let others = reviewed.nodes.into_iter();
    let others = others.filter(|node| !known.contains(&node.id));
    let mut pulls: Vec<Pull> = requested
        .nodes
        .into_iter()
        .map(|node| (node, true))
        .chain(others.map(|node| (node, false)))
        .filter_map(|(node, asked)| pull(node, asked))
        .collect();
    pulls.sort_by_key(|pull| std::cmp::Reverse(pull.updated));
    Ok(pulls)
}

fn pull(node: Node, asked: bool) -> Option<Pull> {
    let mut reviews = node.reviews.nodes.iter().rev();
    let seen = reviews
        .find(|review| review.viewer_did_author && review.state != "PENDING")
        .and_then(|review| Some(review.commit.as_ref()?.oid.as_str()));
    let why = match (asked, seen) {
        (true, None) => Why::Asked,
        (true, Some(_)) => Why::AskedAgain,
        (false, Some(seen)) if seen != node.head_ref_oid => Why::Updated,
        (false, _) => return None,
    };
    let commits = &node.commits.nodes;
    let new_commits = seen
        .and_then(|seen| commits.iter().rposition(|pushed| pushed.commit.oid == seen))
        .map_or(0, |index| commits.len() - index - 1);
    let checks = commits
        .last()
        .and_then(|pushed| pushed.commit.status_check_rollup.as_ref())
        .map_or(Checks::None, |checked| match checked.state.as_str() {
            "SUCCESS" => Checks::Passed,
            "FAILURE" | "ERROR" => Checks::Failed,
            _ => Checks::Running,
        });
    Some(Pull {
        number: node.number,
        title: node.title,
        url: node.url,
        repository: node.repository.name,
        draft: node.is_draft,
        updated: unix(&node.updated_at).unwrap_or(0),
        additions: node.additions,
        deletions: node.deletions,
        why,
        checks,
        new_commits,
    })
}

/// Reads `2026-12-28T19:04:00Z`.
fn unix(time: &str) -> Option<i64> {
    let mut parts = time.split(|c: char| !c.is_ascii_digit());
    let mut next = || parts.next()?.parse::<i64>().ok();
    let (year, month, day) = (next()?, next()?, next()?);
    let (hour, minute, second) = (next()?, next()?, next()?);
    // Years that start in March have their leap day at the end.
    let year = if month < 3 { year - 1 } else { year };
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = 365 * year + year / 4 - year / 100 + year / 400 + of_year - 719_468;
    Some(((days * 24 + hour) * 60 + minute) * 60 + second)
}
