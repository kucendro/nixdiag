use super::firewall::Finding;
use super::networks::{Network, Route};
use crate::facts::{Plane, Scope};
use indexmap::IndexMap;

pub const INTERNET: &str = "internet";
pub const LAN: &str = "lan";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Endpoint {
    Host(String),
    Unit(String, String),
    Internet,
    Network(String),
}

impl Endpoint {
    pub fn host(&self) -> Option<&str> {
        match self {
            Endpoint::Host(h) | Endpoint::Unit(h, _) => Some(h),
            Endpoint::Internet | Endpoint::Network(_) => None,
        }
    }
}

#[derive(Debug)]
pub struct Connection {
    pub from: Endpoint,
    pub to: Endpoint,
    pub label: String,
    pub plane: Plane,
    pub port: Option<u32>,
}

#[derive(Debug)]
pub struct Exposure {
    pub host: String,
    pub unit: Option<String>,
    pub name: Option<String>,
    pub port: u32,
    pub udp: bool,
    pub scope: Option<Scope>,
    pub via: Vec<String>,
    pub targets: Vec<Endpoint>,
}

impl Exposure {
    pub fn node(&self) -> Endpoint {
        match &self.unit {
            Some(u) => Endpoint::Unit(self.host.clone(), u.clone()),
            None => Endpoint::Host(self.host.clone()),
        }
    }
}

#[derive(Debug, Default)]
pub struct Model {
    pub exposed: Vec<Exposure>,
    pub connections: Vec<Connection>,
    pub networks: Vec<Network>,
    pub routes: Vec<Route>,
    pub locations: IndexMap<String, String>,
    pub findings: IndexMap<String, Vec<Finding>>,
}

impl Model {
    pub fn ingress(&self) -> impl Iterator<Item = &Exposure> {
        self.exposed.iter().filter(|x| !self.behind_proxy(x))
    }

    fn behind_proxy(&self, x: &Exposure) -> bool {
        if x.name.is_none() {
            return false;
        }
        let proxies = self
            .exposed
            .iter()
            .filter(|p| p.host != x.host && p.name == x.name);
        proxies.map(Exposure::node).any(|from| {
            self.connections.iter().any(|c| {
                c.from == from && c.to.host() == Some(x.host.as_str()) && c.port == Some(x.port)
            })
        })
    }
}
