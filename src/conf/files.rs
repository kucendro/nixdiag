pub const BOOK: &str = "wiki/book.toml";
pub const SRC: &str = "wiki/src";
pub const CSS: &str = "d2.css";
pub const WIKI_CSS: &str = "wiki/d2.css";
pub const STYLE: &str = "style.css";
pub const WIKI_STYLE: &str = "wiki/style.css";
pub const JS: &str = "d2.js";
pub const WIKI_JS: &str = "wiki/d2.js";
pub const THEME: &str = "theme.d2";

pub mod diagram {
    pub const TOPOLOGY: &str = "topology";
    pub const INPUTS: &str = "inputs";
    pub const NETWORKS: &str = "networks";
    pub const OVERLAY: &str = "overlay";

    pub fn modules(host: &str) -> String {
        format!("modules-{host}")
    }

    pub fn topology(host: &str) -> String {
        format!("{TOPOLOGY}-{host}")
    }

    pub fn themed(stem: &str, theme: &str) -> String {
        format!("{stem}-{theme}.svg")
    }
}

pub mod page {
    pub const SUMMARY: &str = "SUMMARY.md";
    pub const INDEX: &str = "index.md";
    pub const ARCHITECTURE: &str = "architecture.md";
    pub const HOSTS: &str = "hosts.md";
    pub const SERVICES: &str = "services.md";
    pub const ENDPOINTS: &str = "endpoints.md";
    pub const INPUTS: &str = "inputs.md";
    pub const CLOSURES: &str = "closures.md";
    pub const FIREWALL: &str = "firewall.md";

    pub fn host_file(host: &str) -> String {
        format!("host-{host}.md")
    }

    pub fn host(host: &str) -> String {
        url(&host_file(host))
    }

    pub mod anchor {
        pub const FIREWALL: &str = "firewall";
        pub const CLOSURE: &str = "closure";
    }

    pub fn firewall(host: &str) -> String {
        format!("{}#{}", self::host(host), anchor::FIREWALL)
    }

    pub fn closure(host: &str) -> String {
        format!("{}#{}", self::host(host), anchor::CLOSURE)
    }

    pub fn url(file: &str) -> String {
        format!("./{}.html", file.trim_end_matches(".md"))
    }
}

pub mod chart {
    pub const TIMELINE: &str = "inputs-timeline.svg";
    pub const CLOSURES: &str = "closures.svg";
    pub const STORE_PATHS: &str = "store-paths.svg";

    pub fn host_closure(host: &str) -> String {
        format!("closures-{host}.svg")
    }
}
