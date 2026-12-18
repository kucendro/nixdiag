use super::{codes, table, Page, Wiki};
use crate::conf::files::page;
use crate::facts::{Firewall, Host};
use crate::text::wiki::{code, firewall as t, link, NONE};
use crate::topology::Finding;
use anyhow::Result;
use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

pub(super) struct FirewallPage;

impl Page for FirewallPage {
    fn file(&self) -> &'static str {
        page::FIREWALL
    }

    fn title(&self) -> &'static str {
        t::TITLE
    }

    fn body(&self, w: &Wiki) -> Result<Option<Vec<String>>> {
        if !w.firewall {
            return Ok(None);
        }
        let hosts = walls(w);
        if hosts.is_empty() {
            return Ok(None);
        }
        let mut o = Vec::new();
        if let Some(grid) = grid(w, &hosts) {
            o.extend([t::KEY.into(), grid]);
        }
        let needed = needed(w, &hosts);
        if !needed.is_empty() {
            o.extend([t::NEEDED.into(), table(t::NEEDED_HEAD, needed)]);
        }
        if o.is_empty() {
            o.push(t::CLEAN.into());
        }
        Ok(Some(o))
    }
}

pub(super) fn section(w: &Wiki, host: &str, fw: &Firewall) -> Vec<String> {
    let heading = t::section(page::anchor::FIREWALL);
    if !fw.enable {
        return vec![heading, t::OFF.into()];
    }
    let found = findings(w, host);
    let findings = if found.is_empty() {
        t::CLEAN.into()
    } else {
        t::findings(&found.iter().map(finding).join("\n"))
    };
    vec![heading, table(t::HEAD, rules(fw)), findings]
}

fn findings<'a>(w: &Wiki<'a>, host: &str) -> &'a [Finding] {
    w.model.findings.get(host).map_or(&[], Vec::as_slice)
}

fn walls<'a>(w: &Wiki<'a>) -> Vec<(&'a str, &'a Firewall)> {
    let wall =
        |(host, f): (&'a String, &'a Host)| Some((host.as_str(), &f.as_nixos()?.network.firewall));
    w.facts.hosts.iter().filter_map(wall).collect()
}

#[derive(Clone, PartialEq, Eq)]
enum Cell {
    Off,
    Every,
    On(BTreeSet<String>),
    Trusted,
}

type Cells = Vec<Option<Cell>>;

fn widen(cell: Option<Cell>, on: Option<&String>) -> Cell {
    match (cell, on) {
        (Some(Cell::On(mut set)), Some(i)) => {
            set.insert(i.clone());
            Cell::On(set)
        }
        (None, Some(i)) => Cell::On(BTreeSet::from([i.clone()])),
        _ => Cell::Every,
    }
}

fn cell(c: &Option<Cell>) -> String {
    match c {
        None => t::EMPTY.into(),
        Some(Cell::Off) => t::every(t::OFF_CELL),
        Some(Cell::Every) => t::every(t::ANY),
        Some(Cell::On(on)) => t::named(&on.iter().join(" ")),
        Some(Cell::Trusted) => t::named(t::ALL_PORTS),
    }
}

fn row(label: &str, cells: &Cells) -> String {
    t::row(label, &cells.iter().map(cell).join(""))
}

fn weight(cells: &Cells) -> (usize, usize) {
    let every = |c: &&Cell| matches!(c, Cell::Every | Cell::Off);
    let set = cells.iter().flatten();
    (set.clone().count(), set.filter(every).count())
}

fn grid(w: &Wiki, hosts: &[(&str, &Firewall)]) -> Option<String> {
    let blank = || vec![None; hosts.len()];
    let mut unused: BTreeMap<(bool, u32), Cells> = BTreeMap::new();
    let mut trusted: BTreeMap<&str, Cells> = BTreeMap::new();
    for (col, (host, _)) in hosts.iter().enumerate() {
        for f in findings(w, host) {
            match f {
                Finding::Unused { port, udp, on } => {
                    let c = &mut unused.entry((*udp, *port)).or_insert_with(blank)[col];
                    *c = Some(widen(c.take(), on.as_ref()));
                }
                Finding::Trusted(i) => {
                    trusted.entry(i).or_insert_with(blank)[col] = Some(Cell::Trusted);
                }
                Finding::Closed { .. } | Finding::Blocked { .. } => {}
            }
        }
    }
    let off: Cells = hosts
        .iter()
        .map(|(_, fw)| (!fw.enable).then_some(Cell::Off))
        .collect();
    let mut ports = runs(unused);
    ports.sort_by_key(|(_, cells)| Reverse(weight(cells)));
    let trusted = trusted.into_iter().map(|(i, c)| (i.to_string(), c));

    let groups = [
        (t::OFF_GROUP, vec![(t::EVERY.to_string(), off)]),
        (t::UNUSED_GROUP, ports),
        (t::TRUSTED_GROUP, trusted.collect()),
    ];
    let span = hosts.len() + 1;
    let body = groups
        .into_iter()
        .filter_map(|(title, rows)| {
            let rows = rows.into_iter().filter(|(_, c)| weight(c).0 > 0);
            let rows = rows.map(|(label, cells)| row(&label, &cells)).collect_vec();
            (!rows.is_empty()).then(|| once(t::group(title, span)).chain(rows))
        })
        .flatten()
        .join("\n");
    let head = hosts
        .iter()
        .map(|(host, _)| t::column(host, &page::firewall(host)))
        .join("");
    (!body.is_empty()).then(|| t::grid(&head, &body))
}

fn runs(unused: BTreeMap<(bool, u32), Cells>) -> Vec<(String, Cells)> {
    let mut runs: Vec<(bool, u32, u32, Cells)> = Vec::new();
    for ((udp, port), cells) in unused {
        match runs.last_mut() {
            Some((u, _, end, c)) if *u == udp && *end + 1 == port && *c == cells => *end = port,
            _ => runs.push((udp, port, port, cells)),
        }
    }
    let label = |udp, from: u32, to: u32| {
        let ports = if from == to {
            from.to_string()
        } else {
            t::range(from, to)
        };
        t::proto(&ports, udp)
    };
    runs.into_iter()
        .map(|(udp, from, to, cells)| (label(udp, from, to), cells))
        .collect()
}

fn needed(w: &Wiki, hosts: &[(&str, &Firewall)]) -> Vec<[String; 4]> {
    let row = |host: &str, f: &Finding| {
        let (by, port, udp, on) = match f {
            Finding::Closed {
                unit,
                port,
                udp,
                scope,
                on,
            } => {
                let unit = unit.as_deref().map_or(t::HOST.into(), code);
                (t::exposes(&unit, scope.label()), *port, *udp, on)
            }
            Finding::Blocked { from, port, on } => (code(from), *port, false, on),
            Finding::Unused { .. } | Finding::Trusted(_) => return None,
        };
        let host = link(host, &page::firewall(host));
        Some([host, t::port(port, udp), by, codes(on, ", ")])
    };
    hosts
        .iter()
        .flat_map(|(host, _)| findings(w, host).iter().filter_map(|f| row(host, f)))
        .collect()
}

fn finding(f: &Finding) -> String {
    let on = |on: &[String]| codes(on, ", ");
    match f {
        Finding::Unused { port, udp, on } => t::unused(
            &t::port(*port, *udp),
            &on.as_deref().map_or(t::ALL.into(), code),
        ),
        Finding::Closed {
            unit,
            port,
            udp,
            scope,
            on: at,
        } => t::closed(
            &unit.as_deref().map_or(t::HOST.into(), code),
            &t::port(*port, *udp),
            scope.label(),
            &on(at),
        ),
        Finding::Trusted(i) => t::open_all(i),
        Finding::Blocked { from, port, on: at } => {
            t::blocked(from, &t::port(*port, false), &on(at))
        }
    }
}

fn rules(fw: &Firewall) -> Vec<[String; 3]> {
    let all = once((t::ALL.to_string(), &fw.rules));
    let own = fw.interfaces.iter().map(|(i, r)| (code(i), r));
    let open = all.chain(own).map(|(i, r)| {
        [
            i,
            ports(&r.tcp, &r.tcp_ranges),
            ports(&r.udp, &r.udp_ranges),
        ]
    });
    let trusted = fw
        .trusted
        .iter()
        .map(|i| [t::trusted(i), t::EVERY.into(), t::EVERY.into()]);
    open.chain(trusted).collect()
}

fn ports(single: &[u32], ranges: &[(u32, u32)]) -> String {
    let ranges = ranges.iter().map(|(a, b)| t::range(*a, *b));
    let all = single
        .iter()
        .map(u32::to_string)
        .chain(ranges)
        .collect_vec();
    if all.is_empty() {
        NONE.into()
    } else {
        codes(all, ", ")
    }
}
