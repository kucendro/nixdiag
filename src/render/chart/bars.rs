use super::{bar_axis, height, one_line, options, paint, Band, Style, GIB, MIB};
use crate::text::chart as t;
use anyhow::Result;
use charts_rs::HorizontalBarChart;
use itertools::Itertools;
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    Bytes,
    Count,
}

impl Measure {
    fn unit(self, largest: u64) -> (f32, &'static str) {
        match self {
            Measure::Count => (1.0, t::COUNT),
            Measure::Bytes if largest as f32 >= GIB => (GIB, t::GIB),
            Measure::Bytes => (MIB, t::MIB),
        }
    }
}

pub struct Row {
    pub label: String,
    pub bands: Vec<(Band, u64)>,
}

impl Row {
    fn total(&self) -> u64 {
        self.bands.iter().map(|(_, v)| v).sum()
    }

    fn value(&self, band: Band, per: f32) -> Option<f32> {
        let v: u64 = self
            .bands
            .iter()
            .filter(|(b, _)| *b == band)
            .map(|(_, v)| v)
            .sum();
        (v > 0).then(|| v as f32 / per)
    }
}

pub fn bars(rows: &[Row], measure: Measure, style: &Style) -> Result<String> {
    let (per, axis) = measure.unit(rows.iter().map(Row::total).max().unwrap_or(0));
    let rows: Vec<&Row> = rows.iter().rev().collect();
    let bands: Vec<Band> = rows
        .iter()
        .flat_map(|r| &r.bands)
        .filter(|(_, v)| *v > 0)
        .map(|(b, _)| *b)
        .unique()
        .collect();
    let series: Vec<_> = bands
        .iter()
        .map(|b| {
            let data: Vec<Option<f32>> = rows.iter().map(|r| r.value(*b, per)).collect();
            json!({"name": b.legend(), "data": data, "stack": "total"})
        })
        .collect();
    let colors: Vec<&str> = bands.iter().map(|b| style.color(&b.color())).collect();
    let labels = rows.iter().map(|r| r.label.clone()).collect();
    let mut extra = bar_axis(style, labels);
    extra["series_list"] = series.into();
    extra["series_colors"] = colors.into();
    extra["legend_show"] = (bands != [Band::Solid]).into();
    extra["y_axis_configs"][0]["axis_formatter"] = axis.into();
    let mut chart = HorizontalBarChart::from_json(&options(style, height(rows.len()), extra))?;
    paint(&mut chart, style);
    one_line(&chart.svg()?)
}
