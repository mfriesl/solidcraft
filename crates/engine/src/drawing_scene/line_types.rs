//! The line types a drawing sets for its layers ([`LineTypes`]), on a sheet's lines once they are all in
//! place: nothing that reads the lines before then (a pick, a dimension that keeps clear of an outline,
//! a view's break) takes a visible edge drawn dashed for a hidden one.
//!
//! - **Lengths** follow the line group of the view a line is drawn for, or of the sheet, and the width
//!   its layer has in that group, as the lengths of hidden edges and centre lines do. A weight of the
//!   layer's own leaves them as they are.
//! - **Shapes stay whole:** an arrowhead, a cutting line's ends and turns, and the dashes inside a
//!   symbol are part of a mark, so its layer's line type passes them by ([`keeps_its_form`]).
//! - A line already in its layer's type keeps its pattern and where the pattern starts.

use std::collections::BTreeMap;

use cad_geom::path::DashPhase;
use cad_values::Seg2;
use solidcraft_doc::drawing::Drawing;
use solidcraft_geom::Seg2Geom;
use solidcraft_geom::paper::line::{Layer, LineGroup, LineTypes};
use solidcraft_geom::paper::{Dashes, Group, Item, ObjectKind};

use super::DrawnView;

/// The line types of a sheet's layers, and what their lengths follow.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SheetLineTypes {
    types: LineTypes,
    /// Whether the sheet's centre lines are ISO's ([`super::is_iso_a_sheet`]).
    iso: bool,
    sheet: LineGroup,
    /// Each view's line group, by its id.
    views: BTreeMap<u64, LineGroup>,
}

impl SheetLineTypes {
    /// Those of sheet `sheet` of `d`, with `on` the views on it. Empty when the drawing sets none, so a
    /// line group changed then is no change here.
    pub(super) fn of(d: &Drawing, sheet: u64, iso: bool, on: &[(u64, DrawnView, cad_values::Vec2)]) -> SheetLineTypes {
        if d.line_types.is_empty() {
            return SheetLineTypes::default();
        }
        let views = on.iter().map(|(id, view, _)| (*id, view.pens().group)).collect();
        SheetLineTypes { types: d.line_types, iso, sheet: d.sheet_pens(sheet).group, views }
    }

    /// Draws `groups`' lines in their layers' types, each group for the view `of` gives for its object,
    /// else for the view it is, else for the sheet.
    pub(super) fn draw<'a>(&self, groups: impl Iterator<Item = &'a mut Group>, of: &BTreeMap<u64, u64>) {
        if self.types.is_empty() {
            return;
        }
        for group in groups {
            let view = of.get(&group.object).copied().unwrap_or(group.object);
            self.draw_group(group, self.views.get(&view).copied().unwrap_or(self.sheet));
        }
    }

    fn draw_group(&self, group: &mut Group, line_group: LineGroup) {
        let kind = group.kind;
        let mut phase = DashPhase::default();
        let mut last = None;
        for item in &mut group.items {
            let shape = (&*item).into();
            let Item::Stroke { path, closed, pattern, layer, .. } = item else { continue };
            let Some(Layer::Pen(pen)) = solidcraft_io::paper::layer(kind, shape, *layer) else { continue };
            let Some(line_type) = self.types.get(pen).filter(|_| !keeps_its_form(kind, pattern.is_some(), layer.is_some())) else { continue };
            // Named, as its dashes no longer say which layer it is on.
            *layer = Some(Layer::Pen(pen));
            let lengths_mm = line_type.lengths_mm(pen.kind().width_mm(line_group), self.iso);
            if pattern.as_ref().is_some_and(|now| now.lengths_mm == lengths_mm) {
                continue;
            }
            if lengths_mm.is_empty() {
                *pattern = None;
            } else if kind == ObjectKind::View {
                // An edge runs on from the one before it on its layer where they meet.
                if last.replace(pen) != Some(pen) {
                    phase.reset();
                }
                let mut dashes = Dashes { lengths_mm, phase_mm: 0.0 };
                crate::drawing_view::carry_dashes(&mut phase, path, *closed, &mut dashes);
                *pattern = Some(dashes);
            } else if *closed {
                *pattern = Some(Dashes { lengths_mm, phase_mm: 0.0 });
            } else {
                *pattern = Some(crate::drawing_view::centred_dashes(lengths_mm, path.iter().map(Seg2::length).sum()));
            }
        }
    }
}

/// Whether a stroke of a group of `kind` is part of a mark's fixed shape, which no line type changes: in
/// a symbol what is `patterned` (a weld's identification line), and in an annotation or a title block
/// what is `named` as on the layer its group is on anyway (an arrowhead, an end of a cutting line, the
/// projection symbol) or, in a title block, patterned (that symbol's centre lines).
fn keeps_its_form(kind: ObjectKind, patterned: bool, named: bool) -> bool {
    match kind {
        ObjectKind::FeatureFrame | ObjectKind::DatumFeature | ObjectKind::WeldAnnotation | ObjectKind::PlacedSymbol => patterned,
        ObjectKind::TitleBlock => patterned || named,
        ObjectKind::Dimension | ObjectKind::Note | ObjectKind::Balloon | ObjectKind::RevisionTag | ObjectKind::ViewLabel => named,
        ObjectKind::View
        | ObjectKind::CentreMark
        | ObjectKind::CentreLine
        | ObjectKind::Sketch
        | ObjectKind::SheetBorder
        | ObjectKind::DrawingBorder
        | ObjectKind::PartsList
        | ObjectKind::RevisionTable
        | ObjectKind::SheetImage
        | ObjectKind::Provenance
        | ObjectKind::Fill => false,
    }
}

/// Names the strokes of `marks`, such as open arrowheads, as on `pen`'s layer, so they stay solid when
/// the lines they end have another line type ([`keeps_its_form`]).
pub(crate) fn name_marks<'a>(marks: impl IntoIterator<Item = &'a mut Item>, pen: solidcraft_geom::paper::line::Pen) {
    for mark in marks {
        if let Item::Stroke { layer, .. } = mark {
            *layer = Some(Layer::Pen(pen));
        }
    }
}
