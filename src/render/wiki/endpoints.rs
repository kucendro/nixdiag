#[cfg(test)]
mod tests;

use super::{code, table, Page, Wiki};
use crate::conf::files::page;
use crate::facts::Scope;
use crate::text::wiki::{endpoints as t, link, NONE};
use crate::topology::{Endpoint, Exposure, INTERNET};
use anyhow::Result;
use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

struct Row {
    host: String,
    service: String,
    endpoint: String,
    port: u32,
    udp: bool,
    named: bool,
    scope: Option<Scope>,
}

impl Row {
    fn address(&self, label: &str) -> String {
        if !self.named || self.udp {
            let udp = if self.udp { t::UDP } else { "" };
            return code(format!("{label}{}{udp}", t::port(self.port)));
        }
        let (scheme, port) = match self.port {
            80 => (t::HTTP, String::new()),
            443 => (t::HTTPS, String::new()),
            p => (t::HTTP, t::port(p)),
        };
        t::link(
            &format!("{label}{port}"),
            &t::url(scheme, &self.endpoint, &port),
        )
    }
}

pub(super) struct Endpoints;

impl Page for Endpoints {
    fn file(&self) -> &'static str {
        page::ENDPOINTS
    }

    fn title(&self) -> &'static str {
        t::TITLE
    }

    fn body(&self, w: &Wiki) -> Result<Option<Vec<String>>> {
        let rows = rows(w);
        if rows.is_empty() {
            return Ok(Some(vec![table(t::HEAD, Vec::<[String; 3]>::new())]));
        }
        let reaches = [
            (Some(Scope::Public), t::PUBLIC),
            (Some(Scope::Mesh), t::VPN),
            (Some(Scope::Lan), t::LAN),
            (None, t::UNKNOWN),
        ];
        let mut o = Vec::new();
        for (reach, title) in reaches {
            let these = rows.iter().filter(|r| r.scope == reach).collect_vec();
            if !these.is_empty() {
                o.extend([title.into(), table(t::HEAD, groups(&these))]);
            }
        }
        Ok(Some(o))
    }
}

pub(super) fn reach(w: &Wiki) -> (usize, usize) {
    let rows = rows(w);
    let count = |s: Scope| rows.iter().filter(|r| r.scope == Some(s)).count();
    (count(Scope::Public), count(Scope::Mesh))
}

fn groups(rows: &[&Row]) -> Vec<[String; 3]> {
    let mut by: BTreeMap<(&str, &str), Vec<&Row>> = BTreeMap::new();
    for r in rows {
        by.entry((&r.host, &r.service)).or_default().push(r);
    }
    by.into_iter()
        .flat_map(|((host, service), rows)| {
            reached(&rows)
                .into_iter()
                .map(move |at| [link(host, &page::host(host)), service.to_string(), at])
        })
        .collect()
}

fn reached(rows: &[&Row]) -> Vec<String> {
    let names: BTreeSet<&str> = rows
        .iter()
        .filter(|r| r.named)
        .map(|r| r.endpoint.as_str())
        .collect();
    let under = suffixes(&names);
    let mut lines: BTreeMap<Option<&str>, Vec<String>> = BTreeMap::new();
    for r in rows {
        let suffix = under.get(r.endpoint.as_str()).copied().filter(|_| r.named);
        let label = match (suffix, r.named) {
            (Some(s), _) => &r.endpoint[..r.endpoint.len() - s.len() - 1],
            (None, true) => r.endpoint.as_str(),
            (None, false) => "",
        };
        lines.entry(suffix).or_default().push(r.address(label));
    }
    lines
        .into_iter()
        .map(|(suffix, chips)| {
            let chips = chips.join(" ");
            suffix.map_or(chips.clone(), |s| t::under(s, &chips))
        })
        .collect()
}

fn parents(name: &str) -> impl Iterator<Item = &str> {
    let dots = name.match_indices('.').map(move |(i, _)| &name[i + 1..]);
    dots.filter(|s| s.contains('.'))
}

fn suffixes<'a>(names: &BTreeSet<&'a str>) -> BTreeMap<&'a str, &'a str> {
    let candidates: BTreeSet<&str> = names.iter().flat_map(|n| parents(n)).collect();
    let longest_first = candidates
        .into_iter()
        .sorted_by_key(|s| (Reverse(s.matches('.').count()), *s));
    let mut under = BTreeMap::new();
    for suffix in longest_first {
        let free = names
            .iter()
            .copied()
            .filter(|n| !under.contains_key(n) && parents(n).any(|p| p == suffix))
            .collect_vec();
        if free.len() > 1 {
            under.extend(free.into_iter().map(|n| (n, suffix)));
        }
    }
    under
}

fn service(x: &Exposure) -> String {
    if x.targets.is_empty() {
        return x.unit.as_deref().unwrap_or(NONE).into();
    }
    x.targets
        .iter()
        .map(|e| match e {
            Endpoint::Unit(_, s) | Endpoint::Host(s) | Endpoint::Network(s) => s.as_str(),
            Endpoint::Internet => INTERNET,
        })
        .join(", ")
}

fn rows(w: &Wiki) -> Vec<Row> {
    let rows = w.model.ingress().map(|x| Row {
        endpoint: x
            .name
            .clone()
            .unwrap_or_else(|| t::unnamed(&x.host, x.port)),
        port: x.port,
        udp: x.udp,
        scope: x.scope,
        host: x.host.clone(),
        service: service(x),
        named: x.name.is_some(),
    });
    rows.sorted_by(|a, b| (&a.endpoint, a.port, a.udp).cmp(&(&b.endpoint, b.port, b.udp)))
        .collect()
}
