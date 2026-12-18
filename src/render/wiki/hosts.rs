use super::endpoints::reach;
use super::{
    closures, code, codes, diagram, firewall, repo_services, services, table, tiles, Child, Page,
    Wiki,
};
use crate::closures::{Closures, Total};
use crate::conf::files::diagram::{modules, topology};
use crate::conf::files::page;
use crate::facts::{DarwinHost, Gateway, Host, Interface, Network, NixosHost};
use crate::human::{Bytes, Count};
use crate::text::wiki::{hosts as t, link, KV, NONE};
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
        Ok(Some(vec![fleet(w), compare(w)]))
    }

    fn children(&self, w: &Wiki) -> Result<Vec<Child>> {
        let build = |(host, f): (&String, &Host)| {
            let mut o = Vec::new();
            match f {
                Host::Nixos(n) => host_nixos(&mut o, w, host, n)?,
                Host::Darwin(d) => host_darwin(&mut o, d, location(w, host)),
            }
            for (title, stem) in [(t::TOPOLOGY, topology(host)), (t::MODULES, modules(host))] {
                if let Some(board) = diagram(w, &stem) {
                    o.extend([title.into(), board]);
                }
            }
            Ok(Child {
                title: host.clone(),
                file: page::host_file(host),
                body: o,
            })
        };
        w.facts.hosts.iter().map(build).collect()
    }
}

fn location<'a>(w: &'a Wiki, host: &str) -> &'a str {
    w.model.locations.get(host).map_or(NONE, String::as_str)
}

enum Wall {
    Off,
    Findings(usize),
}

fn wall(w: &Wiki, host: &str, f: &NixosHost) -> Option<Wall> {
    let state = || {
        if f.network.firewall.enable {
            Wall::Findings(w.model.findings.get(host).map_or(0, Vec::len))
        } else {
            Wall::Off
        }
    };
    w.firewall.then(state)
}

fn measured<'a>(w: &Wiki<'a>) -> Option<&'a Closures> {
    w.closures.filter(|cs| !cs.hosts.is_empty())
}

fn closure(w: &Wiki, host: &str) -> Option<Total> {
    w.closures?.hosts.get(host).map(|c| c.total())
}

fn fleet(w: &Wiki) -> String {
    let (public, vpn) = reach(w);
    let mut items = vec![
        (t::HOSTS, w.facts.hosts.len().to_string(), None),
        (
            t::SERVICES,
            services::index(w).len().to_string(),
            Some(page::url(page::SERVICES)),
        ),
        (
            t::PUBLIC,
            public.to_string(),
            Some(page::url(page::ENDPOINTS)),
        ),
        (t::VPN, vpn.to_string(), Some(page::url(page::ENDPOINTS))),
    ];
    if w.firewall {
        let n: usize = w.model.findings.values().map(Vec::len).sum();
        items.push((t::FINDINGS, n.to_string(), Some(page::url(page::FIREWALL))));
    }
    if let Some(cs) = measured(w) {
        let size = Bytes(cs.deduped().size).to_string();
        items.push((t::CLOSURE, size, Some(page::url(page::CLOSURES))));
    }
    tiles(items)
}

fn compare(w: &Wiki) -> String {
    let mut head = vec![t::HOST, t::LOCATION, t::SERVICES, t::PACKAGES];
    head.extend(measured(w).map(|_| t::CLOSURE));
    head.extend(w.firewall.then_some(t::FINDINGS));
    let width = head.len();
    let rows = w.facts.hosts.iter().map(|(host, f)| {
        let mut row = vec![link(host, &page::host(host)), location(w, host).into()];
        let Some(n) = f.as_nixos() else {
            row.resize(width, NONE.into());
            return row;
        };
        row.push(repo_services(&n.base, w.repo).len().to_string());
        row.push(n.pkg_count.to_string());
        if measured(w).is_some() {
            let size =
                closure(w, host).map(|c| link(&Bytes(c.size).to_string(), &page::closure(host)));
            row.push(size.unwrap_or(NONE.into()));
        }
        if let Some(wall) = wall(w, host, n) {
            let text = match wall {
                Wall::Off => t::FIREWALL_OFF.into(),
                Wall::Findings(k) => k.to_string(),
            };
            row.push(link(&text, &page::firewall(host)));
        }
        row
    });
    table(head, rows)
}

fn host_nixos(o: &mut Vec<String>, w: &Wiki, host: &str, f: &NixosHost) -> Result<()> {
    let svcs = repo_services(&f.base, w.repo);
    o.extend(f.base.description.clone());

    let mut items = vec![
        (t::SERVICES, svcs.len().to_string(), None),
        (t::PACKAGES, f.pkg_count.to_string(), None),
    ];
    if let Some(c) = closure(w, host) {
        let at = Some(page::closure(host));
        items.push((t::CLOSURE, Bytes(c.size).to_string(), at.clone()));
        items.push((t::PATHS, Count(c.paths).to_string(), at));
    }
    if let Some(wall) = wall(w, host, f) {
        let (label, value) = match wall {
            Wall::Off => (t::FIREWALL, t::OFF.into()),
            Wall::Findings(n) => (t::FINDINGS, n.to_string()),
        };
        items.push((label, value, Some(page::firewall(host))));
    }
    o.push(tiles(items));

    let platform = if f.platform.is_empty() {
        t::UNKNOWN_PLATFORM
    } else {
        &f.platform
    };
    let mut rows = vec![
        [t::LOCATION.into(), location(w, host).into()],
        [t::PLATFORM.into(), code(platform)],
    ];
    if !f.state_version.is_empty() {
        rows.push([t::STATE.into(), code(&f.state_version)]);
    }
    rows.push([t::USERS.into(), join_or_dash(&f.users)]);
    rows.push([t::GATEWAY.into(), gateways(&f.network)]);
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

    if w.firewall {
        o.extend(firewall::section(w, host, &f.network.firewall));
    }
    o.extend(closures::section(w, host)?);
    Ok(())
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
