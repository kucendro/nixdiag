use super::super::chart::{self, Mark};
use super::{code, codes, diagram as inline, table, tiles, Page, Wiki};
use crate::conf::files::{chart as svg, diagram, page};
use crate::human::{Date, DAY};
use crate::source::flakelock::{short, Dup, Lock, Locked};
use crate::text::wiki::{inputs as t, NONE};
use anyhow::Result;
use itertools::Itertools;

fn date(l: &Locked) -> String {
    l.last_modified.map_or(NONE.into(), |s| Date(s).to_string())
}

fn pulled_in_by(lock: &Lock, node: &str) -> String {
    let parents = lock.parents_of(node);
    if parents.is_empty() {
        return NONE.into();
    }
    parents
        .iter()
        .map(|e| {
            if e.parent == lock.root {
                t::THIS_FLAKE.to_string()
            } else if e.parent == e.input {
                code(&e.parent)
            } else {
                t::parent_as(&e.parent, &e.input)
            }
        })
        .join(", ")
}

fn diamond(o: &mut Vec<String>, lock: &Lock, d: &Dup) {
    let rows = d.revs.iter().flat_map(|r| {
        let row = |n: &String| [code(short(&r.rev)), pulled_in_by(lock, n)];
        r.nodes.iter().map(row)
    });
    o.push(t::diamond(&d.source));
    o.push(table(t::DIAMOND_HEAD, rows));

    let Some(target) = lock.root_input_for(&d.identity) else {
        return;
    };
    let fixes = d
        .nodes()
        .into_iter()
        .filter(|n| *n != target)
        .flat_map(|n| lock.parents_of(n))
        .filter(|e| e.parent != lock.root)
        .map(|e| t::fix_line(&e.parent, &e.input, &target))
        .sorted()
        .dedup()
        .join("\n");
    if !fixes.is_empty() {
        o.push(t::fix(&target, &fixes));
    }
}

fn lock_age(o: &mut Vec<String>, w: &Wiki, lock: &Lock) -> Result<()> {
    if lock.date_span().is_none() {
        return Ok(());
    }
    let roots = lock.root_inputs();
    let marks: Vec<Mark> = lock
        .inputs()
        .into_iter()
        .map(|(name, locked)| Mark {
            label: name.clone(),
            at: locked.last_modified,
            direct: roots.contains(name.as_str()),
        })
        .collect();
    w.src
        .write(svg::TIMELINE, &chart::timeline(&marks, w.style)?)?;
    o.push(t::AGE.into());
    Ok(())
}

fn counts(lock: &Lock, duplicates: usize) -> String {
    let mut items = vec![
        (t::INPUTS, lock.inputs().len().to_string(), None),
        (t::DUPLICATES, duplicates.to_string(), None),
    ];
    if let Some((lo, hi)) = lock.date_span() {
        items.push((t::SPREAD, t::days((hi - lo) / DAY), None));
    }
    tiles(items)
}

fn all(lock: &Lock) -> String {
    let oldest_first = lock
        .inputs()
        .into_iter()
        .sorted_by_key(|(name, l)| (l.last_modified.is_none(), l.last_modified, name.to_string()));
    let rows =
        oldest_first.map(|(name, l)| [code(name), code(l.source()), code(l.short_rev()), date(l)]);
    t::folded(t::ALL, &table(t::HEAD, rows))
}

pub(super) struct Inputs;

impl Page for Inputs {
    fn file(&self) -> &'static str {
        page::INPUTS
    }

    fn title(&self) -> &'static str {
        t::TITLE
    }

    fn body(&self, w: &Wiki) -> Result<Option<Vec<String>>> {
        w.lock.map(|lock| body(w, lock)).transpose()
    }
}

fn body(w: &Wiki, lock: &Lock) -> Result<Vec<String>> {
    let dups = lock.duplicates();
    let (diamonds, redundant): (Vec<&Dup>, Vec<&Dup>) = dups.iter().partition(|d| d.is_diamond());
    let mut o = vec![counts(lock, diamonds.len())];

    if !diamonds.is_empty() {
        o.push(t::DIAMONDS.into());
        for d in diamonds {
            diamond(&mut o, lock, d);
        }
    }

    if !redundant.is_empty() {
        let rows = redundant
            .iter()
            .map(|d| t::redundant(&d.source, &codes(d.nodes(), ", ")));
        o.push(t::REDUNDANT.into());
        o.push(rows.collect::<Vec<_>>().join("\n"));
    }

    lock_age(&mut o, w, lock)?;
    if let Some(graph) = inline(w, diagram::INPUTS) {
        o.extend([t::GRAPH.into(), graph]);
    }
    o.push(all(lock));
    Ok(o)
}
