use crate::closures::{Closures, Total};
use crate::conf::limits::TREEMAP_TILES;
use crate::human::Count;
use crate::render::chart::{Band, Measure, Row, Tile};
use crate::text::wiki::closures as t;

fn amount(total: &Total, measure: Measure) -> u64 {
    match measure {
        Measure::Bytes => total.size,
        Measure::Count => total.paths as u64,
    }
}

pub(super) fn bar_rows(closures: &Closures, hosts: &[&str], measure: Measure) -> Vec<Row> {
    let comparable = closures.hosts.len() > 1;
    let row = |host: &&str| {
        let h = closures.hosts.get(*host)?;
        let bands = if comparable {
            let s = closures.split(host);
            vec![
                (Band::Shared, amount(&s.shared, measure)),
                (Band::Partial, amount(&s.partial, measure)),
                (Band::Unique, amount(&s.unique, measure)),
            ]
        } else {
            vec![(Band::Solid, amount(&h.total(), measure))]
        };
        Some(Row {
            label: host.to_string(),
            bands,
        })
    };
    hosts.iter().filter_map(row).collect()
}

pub(super) fn treemap_tiles(closures: &Closures, host: &str) -> Vec<Tile> {
    let n = closures.hosts.len();
    let band = |count: usize| match count {
        _ if n < 2 => Band::Solid,
        c if c >= n => Band::Shared,
        1 => Band::Unique,
        _ => Band::Partial,
    };

    let v = closures.package_shares(host);

    let mut tiles: Vec<Tile> = v
        .iter()
        .take(TREEMAP_TILES)
        .map(|s| Tile {
            label: s.name.clone(),
            value: s.size,
            band: band(s.holders),
        })
        .collect();
    let rest: u64 = v.iter().skip(TREEMAP_TILES).map(|s| s.size).sum();
    if rest > 0 {
        tiles.push(Tile {
            label: t::more(Count(v.len() - TREEMAP_TILES)),
            value: rest,
            band: Band::Rest,
        });
    }
    tiles
}
