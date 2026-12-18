use super::*;

fn row(endpoint: &str, port: u32, udp: bool, named: bool) -> Row {
    Row {
        host: "edge".into(),
        service: "nginx".into(),
        endpoint: endpoint.into(),
        port,
        udp,
        named,
        scope: Some(Scope::Public),
    }
}

fn web(endpoint: &str) -> Row {
    row(endpoint, 443, false, true)
}

#[test]
fn a_shared_parent_is_written_once_and_lone_names_stay_whole() {
    let names: BTreeSet<&str> = [
        "kucendro.com",
        "www.kucendro.com",
        "kucendro.dev",
        "archive.kucendro.dev",
        "infra.kucendro.dev",
        "mcp.assistant.kucendro.dev",
    ]
    .into();
    let under = suffixes(&names);
    assert_eq!(under.get("archive.kucendro.dev"), Some(&"kucendro.dev"));
    assert_eq!(
        under.get("mcp.assistant.kucendro.dev"),
        Some(&"kucendro.dev")
    );
    assert_eq!(under.get("www.kucendro.com"), None);
    assert_eq!(under.get("kucendro.dev"), None);
}

#[test]
fn the_longest_shared_parent_wins() {
    let names: BTreeSet<&str> = [
        "git.home.kucendro.dev",
        "vault.home.kucendro.dev",
        "archive.kucendro.dev",
        "infra.kucendro.dev",
    ]
    .into();
    let under = suffixes(&names);
    assert_eq!(
        under.get("git.home.kucendro.dev"),
        Some(&"home.kucendro.dev")
    );
    assert_eq!(under.get("infra.kucendro.dev"), Some(&"kucendro.dev"));
}

#[test]
fn a_bare_top_level_domain_never_groups() {
    let names: BTreeSet<&str> = ["kucendro.com", "example.com"].into();
    assert!(suffixes(&names).is_empty());
}

#[test]
fn whole_names_come_first_then_one_line_per_parent() {
    let rows = [
        web("kucendro.dev"),
        web("archive.kucendro.dev"),
        web("infra.kucendro.dev"),
    ];
    let lines = reached(&rows.iter().collect_vec());
    assert_eq!(
        lines,
        [
            "[`kucendro.dev`](https://kucendro.dev)",
            "`*.kucendro.dev` [`archive`](https://archive.kucendro.dev) [`infra`](https://infra.kucendro.dev)",
        ]
    );
}

#[test]
fn ports_show_only_where_the_scheme_does_not_imply_them() {
    assert_eq!(
        row("grafana.ts.example", 3000, false, true).address("grafana"),
        "[`grafana:3000`](http://grafana.ts.example:3000)"
    );
    assert_eq!(
        row("plain.example", 80, false, true).address("plain.example"),
        "[`plain.example`](http://plain.example)"
    );
    assert_eq!(
        row("edge:3478", 3478, true, false).address(""),
        "`:3478/udp`"
    );
    assert_eq!(
        row("edge.kucendro.dev", 443, true, true).address("edge.kucendro.dev"),
        "`edge.kucendro.dev:443/udp`"
    );
}
