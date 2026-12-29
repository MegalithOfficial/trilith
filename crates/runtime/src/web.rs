use crate::{
    bindings::trilith::widget::data::{Method, Request, Response},
    manifest::Permissions,
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::BTreeMap, net::SocketAddr, process::Command, sync::LazyLock, time::Duration,
};
use ureq::{
    config::Config,
    http::Uri,
    unversioned::{
        resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
        transport::{DefaultConnector, NextTimeout},
    },
};
use url::Url;

const LARGEST_RESPONSE: u64 = 8 << 20;
const MOST_REDIRECTS: usize = 5;

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        // Followed by hand, to check the host of every redirect.
        .max_redirects(0)
        .http_status_as_error(false)
        .user_agent("trilith")
        .build();
    ureq::Agent::with_parts(config, DefaultConnector::default(), Ipv4First::default())
});

/// Addresses are tried one after another, and where IPv6 only half works each
/// of them takes seconds to fail.
#[derive(Debug, Default)]
struct Ipv4First(DefaultResolver);

impl Resolver for Ipv4First {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let mut addresses = self.0.resolve(uri, config, timeout)?;
        addresses.sort_by_key(SocketAddr::is_ipv6);
        Ok(addresses)
    }
}

/// It is only sent to its own hosts, whatever a widget asks for.
#[derive(Clone, Debug)]
pub struct Secret {
    pub hosts: Vec<String>,
    /// Prints the secret.
    pub command: Vec<String>,
}

pub type Secrets = BTreeMap<String, Secret>;

pub fn secrets() -> Secrets {
    BTreeMap::from([(
        "github".into(),
        Secret {
            hosts: vec!["api.github.com".into()],
            command: ["gh", "auth", "token"].map(String::from).into(),
        },
    )])
}

pub fn check(request: &Request, permissions: &Permissions, secrets: &Secrets) -> Result<Url> {
    let url = Url::parse(&request.url).context("that isn't a web address")?;
    ensure!(
        permissions.allows_url(&url),
        "widget.toml doesn't list {} under hosts",
        url.host_str().unwrap_or("this address")
    );
    if let Some(name) = &request.secret {
        ensure!(
            permissions.secrets.contains(name),
            "widget.toml doesn't list {name} under secrets"
        );
        let secret = secrets
            .get(name)
            .with_context(|| format!("there is no secret called {name}"))?;
        ensure!(
            secret.hosts.iter().any(|host| url.domain() == Some(host)),
            "the {name} secret is not for {}",
            url.host_str().unwrap_or_default()
        );
    }
    Ok(url)
}

/// Blocks.
pub fn send(request: &Request, permissions: &Permissions, secrets: &Secrets) -> Result<Response> {
    let mut url = check(request, permissions, secrets)?;
    let mut method = request.method;
    let mut signed = request.secret.as_deref();

    for _ in 0..=MOST_REDIRECTS {
        let mut builder = ureq::http::Request::builder()
            .method(match method {
                Method::Get => "GET",
                Method::Post => "POST",
            })
            .uri(url.as_str());
        for (name, value) in &request.headers {
            ensure!(
                !["authorization", "cookie", "host"].contains(&name.to_lowercase().as_str()),
                "a widget can't set the {name} header"
            );
            builder = builder.header(name, value);
        }
        if let Some(name) = signed {
            builder = builder.header("authorization", format!("Bearer {}", read(&secrets[name])?));
        }
        let body = match method {
            Method::Get => Vec::new(),
            Method::Post => request.body.clone(),
        };
        let mut response = AGENT
            .run(builder.body(body)?)
            .with_context(|| format!("couldn't reach {}", url.host_str().unwrap_or_default()))?;

        let status = response.status();
        if status.is_redirection()
            && let Some(place) = response.headers().get("location")
        {
            let next = url.join(place.to_str()?)?;
            ensure!(
                permissions.allows_url(&next),
                "{} redirects to {}, which widget.toml doesn't list under hosts",
                url.host_str().unwrap_or_default(),
                next.host_str().unwrap_or_default()
            );
            if next.domain() != url.domain() {
                signed = None;
            }
            if status != 307 && status != 308 {
                method = Method::Get;
            }
            url = next;
            continue;
        }
        return Ok(Response {
            status: status.as_u16(),
            body: response
                .body_mut()
                .with_config()
                .limit(LARGEST_RESPONSE)
                .read_to_vec()
                .context("the response is too large")?,
        });
    }
    bail!("too many redirects")
}

fn read(secret: &Secret) -> Result<String> {
    let (program, arguments) = secret
        .command
        .split_first()
        .context("the secret has no command")?;
    let output = Command::new(program)
        .args(arguments)
        .output()
        .with_context(|| format!("couldn't run {program}"))?;
    ensure!(output.status.success(), "{program} isn't signed in");
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

pub fn picture(url: &str) -> Result<Vec<u8>> {
    if let Ok(url) = Url::parse(url)
        && url.scheme() == "file"
    {
        let path = url.to_file_path().ok().context("not a path")?;
        ensure!(
            path.metadata()?.len() < LARGEST_RESPONSE,
            "the picture is too large"
        );
        return Ok(std::fs::read(path)?);
    }
    let mut response = AGENT.get(url).config().max_redirects(3).build().call()?;
    Ok(response
        .body_mut()
        .with_config()
        .limit(LARGEST_RESPONSE)
        .read_to_vec()?)
}
