mod charts;
#[cfg(test)]
mod tests;

use super::super::chart;
use super::{code, table, tiles, Page, Wiki};
use crate::closures::Closures;
use crate::conf::files::{chart as svg, page};
use crate::conf::limits::TOP_PATHS;
use crate::human::{Bytes, Count};
use crate::render::chart::Measure;
use crate::text::wiki::{closures as t, link, NONE};
use crate::util::{sanitize, store_name};
use anyhow::Result;
use charts::{bar_rows, treemap_tiles};

pub(super) struct ClosuresPage;

impl Page for ClosuresPage {
    fn file(&self) -> &'static str {
        page::CLOSURES
    }

    fn title(&self) -> &'static str {
        t::TITLE
    }

    fn body(&self, w: &Wiki) -> Result<Option<Vec<String>>> {
        w.closures.map(|c| body(w, c)).transpose()
    }
}

fn body(w: &Wiki, closures: &Closures) -> Result<Vec<String>> {
    let hosts: Vec<(&str, u64)> = w
        .facts
        .hosts
        .iter()
        .filter_map(|(n, h)| Some((n.as_str(), h.as_nixos()?.pkg_count)))
        .collect();
    let measured: Vec<&str> = hosts
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| closures.hosts.contains_key(*n))
        .collect();

    let mut o = Vec::new();
    if measured.len() > 1 {
        o.push(fleet(closures));
    }
    if !measured.is_empty() {
        let charts = [
            (Measure::Bytes, svg::CLOSURES, t::SIZE_CAPTION),
            (Measure::Count, svg::STORE_PATHS, t::PATHS_CAPTION),
        ];
        for (measure, file, caption) in charts {
            let rows = bar_rows(closures, &measured, measure);
            w.src.write(file, &chart::bars(&rows, measure, w.style)?)?;
            o.push(t::image(caption, file));
        }
    }
    o.push(table(t::HEAD, summary_rows(closures, &hosts)));
    Ok(o)
}

fn fleet(closures: &Closures) -> String {
    let (deduped, sum) = (closures.deduped().size, closures.naive_sum());
    let size = |b: u64| Bytes(b).to_string();
    tiles([
        (t::DEDUPED, size(deduped), None),
        (t::SUM, size(sum), None),
        (t::SAVED, size(sum.saturating_sub(deduped)), None),
        (t::SHARED, size(closures.shared().size), None),
    ])
}

pub(super) fn section(w: &Wiki, host: &str) -> Result<Vec<String>> {
    let Some((closures, h)) = w.closures.and_then(|c| Some((c, c.hosts.get(host)?))) else {
        return Ok(Vec::new());
    };
    let mut o = vec![t::section(page::anchor::CLOSURE)];
    if closures.served.iter().any(|s| s == host) {
        o.push(t::SERVED.into());
    }
    let tiles = treemap_tiles(closures, host);
    if !tiles.is_empty() {
        let file = svg::host_closure(&sanitize(host));
        w.src.write(&file, &chart::treemap(&tiles, w.style)?)?;
        o.push(t::image(&t::treemap_caption(host), &file));
    }
    let rows = h
        .largest(TOP_PATHS)
        .into_iter()
        .map(|p| [code(store_name(&p.path)), Bytes(p.nar_size).to_string()]);
    o.extend([t::LARGEST.into(), table(t::LARGEST_HEAD, rows)]);
    Ok(o)
}

fn summary_rows(closures: &Closures, hosts: &[(&str, u64)]) -> Vec<[String; 5]> {
    let row = |&(host, packages): &(&str, u64)| {
        let name = link(host, &page::host(host));
        let packages = packages.to_string();
        let Some(h) = closures.hosts.get(host) else {
            return [name, packages, NONE.into(), NONE.into(), NONE.into()];
        };
        let total = h.total();
        [
            name,
            packages,
            Count(total.paths).to_string(),
            Bytes(total.size).to_string(),
            Bytes(closures.unique(host).size).to_string(),
        ]
    };
    hosts.iter().map(row).collect()
}
