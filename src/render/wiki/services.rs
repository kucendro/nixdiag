use super::{codes, repo_services, table, Page, Wiki};
use crate::conf::files::page;
use crate::text::wiki::{link, services as t};
use anyhow::Result;
use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

pub(super) struct Services;

impl Page for Services {
    fn file(&self) -> &'static str {
        page::SERVICES
    }

    fn title(&self) -> &'static str {
        t::TITLE
    }

    fn body(&self, w: &Wiki) -> Result<Option<Vec<String>>> {
        Ok(Some(body(w)))
    }
}

type Index = BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)>;

pub(super) fn index(w: &Wiki) -> Index {
    let mut index = Index::new();
    for (host, f) in &w.facts.hosts {
        let Some(n) = f.as_nixos() else { continue };
        for (name, files) in repo_services(&n.base, w.repo) {
            let e = index.entry(name).or_default();
            e.0.insert(host.clone());
            e.1.extend(files);
        }
    }
    index
}

fn body(w: &Wiki) -> Vec<String> {
    let hosts = w
        .facts
        .hosts
        .iter()
        .filter(|(_, f)| f.as_nixos().is_some())
        .map(|(h, _)| h.as_str())
        .collect_vec();
    let fleet = hosts.len() > 1;
    let (everywhere, some): (Vec<_>, Vec<_>) = index(w)
        .into_iter()
        .map(|(name, (on, _))| (name, on))
        .partition(|(_, on)| fleet && on.len() == hosts.len());

    let mut o = Vec::new();
    if !everywhere.is_empty() {
        o.push(t::EVERYWHERE.into());
        o.push(codes(everywhere.iter().map(|(name, _)| name), " "));
    }
    if !some.is_empty() || everywhere.is_empty() {
        if !everywhere.is_empty() {
            o.push(t::SOME.into());
        }
        o.push(grid(&hosts, some));
    }
    let mut described: BTreeMap<&str, &str> = BTreeMap::new();
    for f in w.facts.hosts.values() {
        for (name, u) in &f.topology().units {
            if let Some(d) = &u.description {
                described.entry(name).or_insert(d);
            }
        }
    }
    o.extend(described.iter().map(|(name, d)| t::unit(name, d)));
    o
}

fn grid(hosts: &[&str], services: Vec<(String, BTreeSet<String>)>) -> String {
    let column = |on: &BTreeSet<String>| hosts.iter().position(|h| on.contains(*h));
    let services = services
        .into_iter()
        .sorted_by_key(|(name, on)| (Reverse(on.len()), column(on), name.clone()));
    let rows = services.map(|(name, on)| {
        let marks = hosts
            .iter()
            .map(|h| if on.contains(*h) { t::ON } else { "" });
        once(name).chain(marks.map(String::from)).collect_vec()
    });
    let links = hosts.iter().map(|h| link(h, &page::host(h))).collect_vec();
    let head = once(t::SERVICE)
        .chain(links.iter().map(String::as_str))
        .collect_vec();
    table(head, rows)
}
