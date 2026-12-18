use super::{code, table, Page, Wiki};
use crate::conf::files::page;
use crate::facts::Scope;
use crate::text::wiki::{endpoints as t, NONE};
use crate::topology::{Endpoint, Exposure, INTERNET};
use anyhow::Result;
use itertools::Itertools;
use std::iter::once;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Row {
    endpoint: String,
    port: u32,
    udp: bool,
    scope: String,
    host: String,
    service: String,
    named: bool,
    locked: bool,
}

impl Row {
    fn name(&self) -> String {
        if !self.named || self.udp {
            return code(&self.endpoint);
        }
        let (scheme, port) = match self.port {
            80 => (t::HTTP, String::new()),
            443 => (t::HTTPS, String::new()),
            p => (t::HTTP, format!(":{p}")),
        };
        t::link(&self.endpoint, scheme, &port)
    }

    fn cells(self) -> [String; 6] {
        let lock = if self.locked { t::LOCK } else { "" }.into();
        let name = self.name();
        let port = self.port.to_string() + if self.udp { t::UDP } else { "" };
        [lock, name, port, self.scope, self.host, self.service]
    }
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
        let hint = rows.iter().any(|r| r.locked).then(t::hint);
        let table = table(t::HEAD, rows.into_iter().map(Row::cells));
        Ok(Some(hint.into_iter().chain(once(table)).collect()))
    }
}

pub(super) fn reach(w: &Wiki) -> (usize, usize) {
    let rows = rows(w);
    let public = rows.iter().filter(|r| r.scope == Scope::Public.label());
    (public.count(), rows.iter().filter(|r| r.locked).count())
}

fn rows(w: &Wiki) -> Vec<Row> {
    let rows = w.model.ingress().map(|x| Row {
        endpoint: x
            .name
            .clone()
            .unwrap_or_else(|| t::unnamed(&x.host, x.port)),
        port: x.port,
        udp: x.udp,
        scope: x.scope.map_or(NONE, Scope::label).into(),
        host: x.host.clone(),
        service: service(x),
        named: x.name.is_some(),
        locked: x.scope == Some(Scope::Mesh),
    });
    rows.sorted().collect()
}
