use super::{code, codes, diagram, repo_services, size_paths, table, Child, Page, Wiki};
use crate::closures::Closures;
use crate::conf::files::diagram::{modules, topology};
use crate::conf::files::page;
use crate::facts::{DarwinHost, Gateway, Host, Interface, Network, NixosHost};
use crate::source::repo::Repo;
use crate::text::wiki::firewall::count;
use crate::text::wiki::{hosts as t, link, KV, NONE, NOT_MEASURED};
use anyhow::Result;
use itertools::Itertools;
use std::fmt::Display;

fn join_or_dash(items: &[impl Display]) -> String {
    if items.is_empty() {
        NONE.into()
    } else {
        items.iter().join(", ")
    }
}

pub(super) struct Hosts;

impl Page for Hosts {
    fn file(&self) -> &'static str {
        page::HOSTS
    }

    fn title(&self) -> &'static str {
        t::TITLE
    }

    fn body(&self, w: &Wiki) -> Result<Option<Vec<String>>> {
        let rows = w
            .facts
            .hosts
            .keys()
            .map(|host| [link(host, &page::host(host)), location(w, host).into()]);
        Ok(Some(vec![table(t::INDEX_HEAD, rows)]))
    }

    fn children(&self, w: &Wiki) -> Vec<Child> {
        let page = |(host, f): (&String, &Host)| {
            let mut o = Vec::new();
            match f {
                Host::Nixos(n) => {
                    let findings = w
                        .firewall
                        .then(|| w.model.findings.get(host).map_or(0, Vec::len));
                    host_nixos(
                        &mut o,
                        host,
                        n,
                        location(w, host),
                        findings,
                        w.repo,
                        w.closures,
                    )
                }
                Host::Darwin(d) => host_darwin(&mut o, d, location(w, host)),
            }
            for (title, stem) in [(t::TOPOLOGY, topology(host)), (t::MODULES, modules(host))] {
                if let Some(board) = diagram(w, &stem) {
                    o.extend([title.into(), board]);
                }
            }
            Child {
                title: host.clone(),
                file: page::host_file(host),
                body: o,
            }
        };
        w.facts.hosts.iter().map(page).collect()
    }
}

fn location<'a>(w: &'a Wiki, host: &str) -> &'a str {
    w.model.locations.get(host).map_or(NONE, String::as_str)
}

fn host_nixos(
    o: &mut Vec<String>,
    host: &str,
    f: &NixosHost,
    location: &str,
    findings: Option<usize>,
    repo: &Repo,
    closures: Option<&Closures>,
) {
    let svcs = repo_services(&f.base, repo);
    o.extend(f.base.description.clone());

    let platform = if f.platform.is_empty() {
        t::UNKNOWN_PLATFORM
    } else {
        &f.platform
    };
    let mut rows = vec![
        [t::LOCATION.into(), location.into()],
        [t::PLATFORM.into(), code(platform)],
    ];
    if !f.state_version.is_empty() {
        rows.push([t::STATE.into(), code(&f.state_version)]);
    }
    rows.push([t::USERS.into(), join_or_dash(&f.users)]);
    rows.push([t::PACKAGES.into(), f.pkg_count.to_string()]);
    if let Some(cs) = closures {
        let closure = cs.hosts.get(host).map(|c| size_paths(&c.total()));
        rows.push([t::CLOSURE.into(), closure.unwrap_or(NOT_MEASURED.into())]);
    }
    if let Some(n) = findings {
        rows.push([t::FIREWALL.into(), link(&count(n), &page::firewall(host))]);
    }
    rows.push([t::GATEWAY.into(), gateways(&f.network)]);
    rows.push([t::SERVICES_COUNT.into(), svcs.len().to_string()]);
    o.push(table(KV, rows));

    if !f.network.interfaces.is_empty() {
        o.push(t::INTERFACES.into());
        o.push(table(
            t::INTERFACES_HEAD,
            f.network.interfaces.iter().map(interface),
        ));
    }

    if !svcs.is_empty() {
        let mut rows = svcs
            .iter()
            .map(|(name, files)| t::service(name, &codes(files, " ")));
        o.push(t::services(&rows.join("\n")));
    }
}

fn gateways(n: &Network) -> String {
    let via = |g: &Gateway| match &g.interface {
        Some(i) => t::via(&code(&g.address), &code(i)),
        None => code(&g.address),
    };
    join_or_dash(&n.gateways.iter().map(via).collect_vec())
}

fn interface((name, i): (&String, &Interface)) -> [String; 4] {
    let detail = i.vlan.map(|v| v.to_string()).or(i.port.map(t::listen));
    let addresses = i
        .dhcp
        .then_some(t::DHCP.to_string())
        .into_iter()
        .chain(i.addresses.iter().map(|a| code(&a.cidr)))
        .collect_vec();
    [
        code(name),
        t::kind(i.kind.label(), detail),
        join_or_dash(&addresses),
        join_or_dash(&i.over.iter().map(code).collect_vec()),
    ]
}

fn host_darwin(o: &mut Vec<String>, f: &DarwinHost, location: &str) {
    o.push(
        f.base
            .description
            .clone()
            .unwrap_or_else(|| t::DARWIN_INTRO.into()),
    );
    o.push(t::list(t::LOCATION, location));
    for (title, items) in [
        (t::DAEMONS, &f.daemons),
        (t::AGENTS, &f.user_agents),
        (t::CASKS, &f.casks),
    ] {
        if !items.is_empty() {
            o.push(t::list(title, &items.iter().sorted().join(", ")));
        }
    }
}
