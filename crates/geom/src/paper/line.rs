//! Kinds of line (#4890 D2a): what a line on a drawing shows, and the width ISO 128-20 gives it in
//! a line group, so no writer or view chooses its own.
//!
//! - Widths come from the standard's series, each about √2 times the one before: 0.13, 0.18, 0.25,
//!   0.35, 0.5, 0.7, 1, 1.4 and 2 mm. A line group is named by its wide line; its narrow line is two
//!   steps down the series, half as wide (wide : narrow = 2 : 1).
//! - A visible edge is a wide line; a hidden edge, a centre line and a thin line (dimension,
//!   leader, a reference part's edge, hatching) are narrow. A hidden line is dashed, 12 line widths
//!   on and 3 off.

use std::collections::BTreeMap;

/// A line group, named by its wide line's width, and saved by it as text: `"0.25"` to `"2"`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum LineGroup {
    #[serde(rename = "0.25")]
    Mm0_25,
    #[serde(rename = "0.35")]
    Mm0_35,
    #[default]
    #[serde(rename = "0.5")]
    Mm0_5,
    #[serde(rename = "0.7")]
    Mm0_7,
    #[serde(rename = "1")]
    Mm1,
    #[serde(rename = "1.4")]
    Mm1_4,
    #[serde(rename = "2")]
    Mm2,
}

/// What a line shows. Saved by its name in lower case (`visible`), as a symbol's strokes are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineKind {
    Visible,
    Hidden,
    Centre,
    Thin,
}

impl LineGroup {
    /// The group a drawing's lines are in until it chooses one.
    pub const DEFAULT: LineGroup = LineGroup::Mm0_5;

    /// The names a group is saved and asked for by, smallest first.
    pub const NAMES: [&'static str; 7] = ["0.25", "0.35", "0.5", "0.7", "1", "1.4", "2"];

    /// Its wide and narrow lines' widths, in millimetres.
    const fn widths_mm(self) -> (f64, f64) {
        match self {
            LineGroup::Mm0_25 => (0.25, 0.13),
            LineGroup::Mm0_35 => (0.35, 0.18),
            LineGroup::Mm0_5 => (0.5, 0.25),
            LineGroup::Mm0_7 => (0.7, 0.35),
            LineGroup::Mm1 => (1.0, 0.5),
            LineGroup::Mm1_4 => (1.4, 0.7),
            LineGroup::Mm2 => (2.0, 1.0),
        }
    }
}

impl LineKind {
    /// Its width in `group`: the wide line for a visible edge, the narrow one for the rest.
    pub const fn width_mm(self, group: LineGroup) -> f64 {
        let (wide, narrow) = group.widths_mm();
        match self {
            LineKind::Visible => wide,
            LineKind::Hidden | LineKind::Centre | LineKind::Thin => narrow,
        }
    }

    /// Its dash and gap in `group`, for a hidden line: ISO 128-20's dashed line, 12 and 3 line widths.
    /// The other kinds are solid until a writer draws them otherwise.
    pub fn dashes_mm(self, group: LineGroup) -> Option<[f64; 2]> {
        match self {
            LineKind::Hidden => {
                let d = self.width_mm(group);
                Some([12.0 * d, 3.0 * d])
            }
            LineKind::Visible | LineKind::Centre | LineKind::Thin => None,
        }
    }
}

/// The thinnest and widest line weight a drawing may set, in millimetres: the thinnest and widest
/// physical lineweights DXF can hold (0.05 and 2.11 mm), so every export keeps the width.
pub const MIN_WEIGHT_MM: f64 = 0.05;
pub const MAX_WEIGHT_MM: f64 = 2.11;

/// A layer of a drawing's lines (#25625): which lines one line weight sets. Saved by its name in
/// lower case (`section_line`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pen {
    /// A view's visible edges, its break lines and a flat pattern's outline.
    Visible,
    /// A view's hidden edges.
    Hidden,
    /// A view's tangent edges, where it draws them.
    Tangent,
    /// Centre marks, centre lines, bend lines and phantom lines.
    Centre,
    /// Dimensions, extension lines, leaders, a detail's outline, and, until they have a weight of
    /// their own, [`Pen::Notes`].
    Dimension,
    /// A section view's cutting line; its ends and turns are drawn twice as wide.
    SectionLine,
    /// A section view's hatching.
    Hatching,
    /// The outline of the material a section view cuts: its cut faces' edges, drawn over the
    /// visible edges there only when the drawing sets a weight for it (architectural sections draw
    /// it heavier than the edges seen beyond).
    SectionOutline,
    /// The lines of the sketches drawn on a sheet or a view.
    Sketch,
    /// The thin lines of threads, where they are seen.
    Thread,
    /// The visible lines of reference parts, and of parts shown in another position.
    Reference,
    /// Notes, balloons and revision tags, with their leaders.
    Notes,
    /// Weld symbols, feature control frames, datum features and placed symbols.
    Symbol,
    /// The borders and the title block.
    TitleBlock,
    /// Parts lists and revision tables.
    Table,
}

impl Pen {
    /// Every layer, in the order a drawing lists them.
    pub const ALL: &'static [Pen] = &[
        Pen::Visible,
        Pen::Hidden,
        Pen::Tangent,
        Pen::Centre,
        Pen::Dimension,
        Pen::SectionLine,
        Pen::Hatching,
        Pen::SectionOutline,
        Pen::Sketch,
        Pen::Thread,
        Pen::Reference,
        Pen::Notes,
        Pen::Symbol,
        Pen::TitleBlock,
        Pen::Table,
    ];

    /// The names a layer is saved and asked for by, in [`Pen::ALL`]'s order.
    pub const NAMES: &'static [&'static str] = &[
        "visible",
        "hidden",
        "tangent",
        "centre",
        "dimension",
        "section_line",
        "hatching",
        "section_outline",
        "sketch",
        "thread",
        "reference",
        "notes",
        "symbol",
        "title_block",
        "table",
    ];

    /// The kind of line it is in a line group, which gives its width until a weight is set. What a
    /// symbol, a border, a title block or a table draws has widths of its own until then; this is
    /// the width of a sketch's line put on their layer.
    pub const fn kind(self) -> LineKind {
        match self {
            // A tangent edge has drawn as wide as a visible edge until a weight says otherwise.
            Pen::Visible | Pen::Tangent | Pen::SectionOutline | Pen::Sketch | Pen::TitleBlock | Pen::Table => LineKind::Visible,
            Pen::Hidden => LineKind::Hidden,
            Pen::Centre => LineKind::Centre,
            Pen::Dimension | Pen::SectionLine | Pen::Hatching | Pen::Thread | Pen::Reference | Pen::Notes | Pen::Symbol => LineKind::Thin,
        }
    }

    /// The layer named `name` ([`Pen::NAMES`]).
    pub fn named(name: &str) -> Option<Pen> {
        Pen::NAMES.iter().position(|n| *n == name).and_then(|i| Pen::ALL.get(i).copied())
    }

    /// Its name ([`Pen::NAMES`]).
    pub fn name(self) -> &'static str {
        match self {
            Pen::Visible => "visible",
            Pen::Hidden => "hidden",
            Pen::Tangent => "tangent",
            Pen::Centre => "centre",
            Pen::Dimension => "dimension",
            Pen::SectionLine => "section_line",
            Pen::Hatching => "hatching",
            Pen::SectionOutline => "section_outline",
            Pen::Sketch => "sketch",
            Pen::Thread => "thread",
            Pen::Reference => "reference",
            Pen::Notes => "notes",
            Pen::Symbol => "symbol",
            Pen::TitleBlock => "title_block",
            Pen::Table => "table",
        }
    }
}

/// A line weight a drawing sets, in millimetres: any width from [`MIN_WEIGHT_MM`] to
/// [`MAX_WEIGHT_MM`], not only ISO 128's series. Saved as a plain number.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct Weight(f64);

impl Weight {
    /// `mm` as a weight, or why it can't be one.
    pub fn mm(mm: f64) -> Result<Weight, String> {
        if mm.is_finite() && (MIN_WEIGHT_MM..=MAX_WEIGHT_MM).contains(&mm) {
            Ok(Weight(mm))
        } else {
            Err(format!("a line weight is from {MIN_WEIGHT_MM} to {MAX_WEIGHT_MM} mm, not {mm}"))
        }
    }

    pub const fn get(self) -> f64 {
        self.0
    }

    /// The weight `text` gives: a number of millimetres, with or without `mm`, or of inches with
    /// `in` or `"` (`0.5`, `0.5 mm`, `0.02in`, `0.02"`).
    pub fn parse(text: &str) -> Result<Weight, String> {
        let text = text.trim();
        let (number, per_unit) = if let Some(n) = text.strip_suffix("mm") {
            (n, 1.0)
        } else if let Some(n) = text.strip_suffix("in").or_else(|| text.strip_suffix('"')) {
            (n, 25.4)
        } else {
            (text, 1.0)
        };
        let value =
            number.trim().parse::<f64>().map_err(|_| format!("a line weight is a width such as 0.35, 0.35 mm or 0.014 in, not \"{text}\""))?;
        Weight::mm(value * per_unit)
    }
}

impl TryFrom<f64> for Weight {
    type Error = String;
    fn try_from(mm: f64) -> Result<Weight, String> {
        Weight::mm(mm)
    }
}

impl From<Weight> for f64 {
    fn from(weight: Weight) -> f64 {
        weight.0
    }
}

/// The line weights a drawing, a sheet or a view sets, by layer (#25625). A layer with none draws
/// in its line group's width, so an empty set draws exactly as ISO 128's groups do. Saved as an
/// object of the layers set: `{"dimension": 0.18, "visible": 0.6}`.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LineWeights {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hidden: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tangent: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub centre: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimension: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section_line: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hatching: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section_outline: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sketch: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_block: Option<Weight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<Weight>,
}

impl LineWeights {
    /// Whether it sets no layer's weight.
    pub fn is_empty(&self) -> bool {
        *self == LineWeights::default()
    }

    /// The weight it sets for `pen`, if any.
    pub const fn get(&self, pen: Pen) -> Option<Weight> {
        match pen {
            Pen::Visible => self.visible,
            Pen::Hidden => self.hidden,
            Pen::Tangent => self.tangent,
            Pen::Centre => self.centre,
            Pen::Dimension => self.dimension,
            Pen::SectionLine => self.section_line,
            Pen::Hatching => self.hatching,
            Pen::SectionOutline => self.section_outline,
            Pen::Sketch => self.sketch,
            Pen::Thread => self.thread,
            Pen::Reference => self.reference,
            Pen::Notes => self.notes,
            Pen::Symbol => self.symbol,
            Pen::TitleBlock => self.title_block,
            Pen::Table => self.table,
        }
    }

    /// Sets (or, with none, clears) `pen`'s weight.
    pub fn set(&mut self, pen: Pen, weight: Option<Weight>) {
        let slot = match pen {
            Pen::Visible => &mut self.visible,
            Pen::Hidden => &mut self.hidden,
            Pen::Tangent => &mut self.tangent,
            Pen::Centre => &mut self.centre,
            Pen::Dimension => &mut self.dimension,
            Pen::SectionLine => &mut self.section_line,
            Pen::Hatching => &mut self.hatching,
            Pen::SectionOutline => &mut self.section_outline,
            Pen::Sketch => &mut self.sketch,
            Pen::Thread => &mut self.thread,
            Pen::Reference => &mut self.reference,
            Pen::Notes => &mut self.notes,
            Pen::Symbol => &mut self.symbol,
            Pen::TitleBlock => &mut self.title_block,
            Pen::Table => &mut self.table,
        };
        *slot = weight;
    }

    /// Each layer's weight from `self`, else from `under`: a view's over its sheet's over its drawing's.
    pub fn over(self, under: LineWeights) -> LineWeights {
        let mut out = under;
        for &pen in Pen::ALL {
            if let Some(weight) = self.get(pen) {
                out.set(pen, Some(weight));
            }
        }
        out
    }
}

/// A type of line (ISO 128-20): its dashes, gaps and dots. Saved and asked for by its name in lower
/// case (`double_chain`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineType {
    /// One unbroken line (type 01).
    Continuous,
    /// Dashes (type 02), as a hidden edge is drawn.
    Dashed,
    /// Dots (type 07).
    Dotted,
    /// A long dash and a dot in turn (type 04), as a centre line is drawn.
    Chain,
    /// A long dash and two dots in turn (type 05), as a phantom line is drawn.
    DoubleChain,
}

impl LineType {
    /// Every type, in the order a drawing lists them.
    pub const ALL: &'static [LineType] = &[LineType::Continuous, LineType::Dashed, LineType::Dotted, LineType::Chain, LineType::DoubleChain];

    /// The name it is saved and asked for by.
    pub const fn name(self) -> &'static str {
        match self {
            LineType::Continuous => "continuous",
            LineType::Dashed => "dashed",
            LineType::Dotted => "dotted",
            LineType::Chain => "chain",
            LineType::DoubleChain => "double_chain",
        }
    }

    /// The type named `name`.
    pub fn named(name: &str) -> Option<LineType> {
        LineType::ALL.iter().copied().find(|of| of.name() == name)
    }

    /// Its dash and gap lengths in turn for a line `width_mm` wide, in millimetres; none for a
    /// continuous line. They are ISO 128-20's (Table 3): a dash of 12 widths, a long one of 24, a dot
    /// of half a width and a gap of 3. Without `iso` a chain line has a shorter long dash and a short
    /// dash for its dot, as the centre lines of a sheet that isn't ISO's have.
    pub fn lengths_mm(self, width_mm: f64, iso: bool) -> Vec<f64> {
        let widths: &[f64] = match self {
            LineType::Continuous => &[],
            LineType::Dashed => &[12.0, 3.0],
            LineType::Dotted => &[0.5, 3.0],
            LineType::Chain if iso => &[24.0, 3.0, 0.5, 3.0],
            LineType::Chain => &[20.0, 3.0, 1.0, 3.0],
            LineType::DoubleChain => &[24.0, 3.0, 0.5, 3.0, 0.5, 3.0],
        };
        widths.iter().map(|widths| widths * width_mm).collect()
    }
}

/// The line types a drawing sets, by layer of lines (#33220). A layer with none draws each of its
/// lines in the type the line has by what it shows. Saved as an object of the layers set:
/// `{"reference": "double_chain"}`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(from = "BTreeMap<Pen, LineType>", into = "BTreeMap<Pen, LineType>")]
pub struct LineTypes([Option<LineType>; Pen::ALL.len()]);

impl LineTypes {
    /// Whether it sets no layer's line type.
    pub fn is_empty(&self) -> bool {
        *self == LineTypes::default()
    }

    fn slot(pen: Pen) -> Option<usize> {
        Pen::ALL.iter().position(|of| *of == pen)
    }

    /// The type it sets for `pen`, if any.
    pub fn get(&self, pen: Pen) -> Option<LineType> {
        LineTypes::slot(pen).and_then(|at| self.0.get(at).copied()).flatten()
    }

    /// Sets (or, with none, clears) `pen`'s type.
    pub fn set(&mut self, pen: Pen, line_type: Option<LineType>) {
        if let Some(slot) = LineTypes::slot(pen).and_then(|at| self.0.get_mut(at)) {
            *slot = line_type;
        }
    }
}

impl From<BTreeMap<Pen, LineType>> for LineTypes {
    fn from(saved: BTreeMap<Pen, LineType>) -> LineTypes {
        let mut out = LineTypes::default();
        for (pen, line_type) in saved {
            out.set(pen, Some(line_type));
        }
        out
    }
}

impl From<LineTypes> for BTreeMap<Pen, LineType> {
    fn from(types: LineTypes) -> Self {
        Pen::ALL.iter().filter_map(|&pen| Some((pen, types.get(pen)?))).collect()
    }
}

/// The layers of a drawing, whose colours it sets (#33220): the layers of lines, and what else a sheet
/// draws. Saved and asked for by [`Layer::name`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "String", into = "&'static str")]
pub enum Layer {
    /// A layer of lines, with its arrowheads and other fills; a border's, a title block's and a
    /// table's words too.
    Pen(Pen),
    /// The words of dimensions, notes, balloons, symbols and view labels.
    Text,
    /// The solid fills and hatches of a sheet's sketches.
    SketchFill,
}

impl Layer {
    /// Every layer, in the order a drawing lists them.
    pub const ALL: &'static [Layer] = &[
        Layer::Pen(Pen::Visible),
        Layer::Pen(Pen::Hidden),
        Layer::Pen(Pen::Tangent),
        Layer::Pen(Pen::Thread),
        Layer::Pen(Pen::Reference),
        Layer::Pen(Pen::Centre),
        Layer::Pen(Pen::SectionLine),
        Layer::Pen(Pen::Hatching),
        Layer::Pen(Pen::SectionOutline),
        Layer::Pen(Pen::Dimension),
        Layer::Pen(Pen::Notes),
        Layer::Text,
        Layer::Pen(Pen::Symbol),
        Layer::Pen(Pen::Sketch),
        Layer::SketchFill,
        Layer::Pen(Pen::TitleBlock),
        Layer::Pen(Pen::Table),
    ];

    /// The name it is saved and asked for by.
    pub fn name(self) -> &'static str {
        match self {
            Layer::Pen(pen) => pen.name(),
            Layer::Text => "text",
            Layer::SketchFill => "sketch_fill",
        }
    }

    /// The layer named `name`.
    pub fn named(name: &str) -> Option<Layer> {
        Layer::ALL.iter().copied().find(|layer| layer.name() == name)
    }

    /// Its place in [`Layer::ALL`].
    pub const fn index(self) -> usize {
        match self {
            Layer::Pen(Pen::Visible) => 0,
            Layer::Pen(Pen::Hidden) => 1,
            Layer::Pen(Pen::Tangent) => 2,
            Layer::Pen(Pen::Thread) => 3,
            Layer::Pen(Pen::Reference) => 4,
            Layer::Pen(Pen::Centre) => 5,
            Layer::Pen(Pen::SectionLine) => 6,
            Layer::Pen(Pen::Hatching) => 7,
            Layer::Pen(Pen::SectionOutline) => 8,
            Layer::Pen(Pen::Dimension) => 9,
            Layer::Pen(Pen::Notes) => 10,
            Layer::Text => 11,
            Layer::Pen(Pen::Symbol) => 12,
            Layer::Pen(Pen::Sketch) => 13,
            Layer::SketchFill => 14,
            Layer::Pen(Pen::TitleBlock) => 15,
            Layer::Pen(Pen::Table) => 16,
        }
    }
}

impl TryFrom<String> for Layer {
    type Error = String;
    fn try_from(name: String) -> Result<Layer, String> {
        Layer::named(&name).ok_or_else(|| format!("`{name}` is not a layer"))
    }
}

impl From<Layer> for &'static str {
    fn from(layer: Layer) -> &'static str {
        layer.name()
    }
}

/// The colours a drawing sets, by layer (#33220), as opaque sRGB bytes. A layer with none keeps the
/// colour it has without them. Saved as an object of the layers set: `{"dimension": [0, 0, 255]}`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "BTreeMap<String, [u8; 3]>", into = "BTreeMap<String, [u8; 3]>")]
pub struct LayerColours([Option<[u8; 3]>; 17]);

impl LayerColours {
    /// Whether it sets no layer's colour.
    pub fn is_empty(&self) -> bool {
        *self == LayerColours::default()
    }

    /// The colour it sets for `layer`, if any.
    pub fn get(&self, layer: Layer) -> Option<[u8; 3]> {
        self.0.get(layer.index()).copied().flatten()
    }

    /// Sets (or, with none, clears) `layer`'s colour.
    pub fn set(&mut self, layer: Layer, colour: Option<[u8; 3]>) {
        if let Some(slot) = self.0.get_mut(layer.index()) {
            *slot = colour;
        }
    }
}

impl TryFrom<BTreeMap<String, [u8; 3]>> for LayerColours {
    type Error = String;
    fn try_from(saved: BTreeMap<String, [u8; 3]>) -> Result<LayerColours, String> {
        let mut out = LayerColours::default();
        for (name, colour) in saved {
            out.set(Layer::named(&name).ok_or_else(|| format!("`{name}` is not a layer"))?, Some(colour));
        }
        Ok(out)
    }
}

impl From<LayerColours> for BTreeMap<String, [u8; 3]> {
    fn from(colours: LayerColours) -> Self {
        Layer::ALL.iter().copied().filter_map(|layer| Some((layer.name().to_string(), colours.get(layer)?))).collect()
    }
}

/// What a line is drawn with: its line group, which gives every dash pattern and each layer's
/// width, and the weights that set some layers' widths instead.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pens {
    pub group: LineGroup,
    pub weights: LineWeights,
}

impl From<LineGroup> for Pens {
    fn from(group: LineGroup) -> Pens {
        Pens { group, weights: LineWeights::default() }
    }
}

impl Pens {
    pub const fn new(group: LineGroup, weights: LineWeights) -> Pens {
        Pens { group, weights }
    }

    /// `pen`'s width in millimetres: its weight, else its kind's width in the line group. Notes
    /// without a weight follow the dimensions, whose weight was theirs before they had one.
    pub fn width_mm(&self, pen: Pen) -> f64 {
        match (self.weights.get(pen), pen) {
            (Some(weight), _) => weight.get(),
            (None, Pen::Notes) => self.width_mm(Pen::Dimension),
            (None, _) => pen.kind().width_mm(self.group),
        }
    }
}

/// What one line is drawn with where it may choose (#25625): a layer, whose width the drawing's
/// weights give, or a width of its own. Saved as the layer's name (`"centre"`) or the width in
/// millimetres (`0.35`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum LineChoice {
    Pen(Pen),
    Width(Weight),
}

impl LineChoice {
    /// The layer it names, whose colour it is drawn in too; none for a width of its own.
    pub const fn pen(self) -> Option<Pen> {
        match self {
            LineChoice::Pen(pen) => Some(pen),
            LineChoice::Width(_) => None,
        }
    }

    /// Its width with `pens`.
    pub fn width_mm(self, pens: &Pens) -> f64 {
        match self {
            LineChoice::Pen(pen) => pens.width_mm(pen),
            LineChoice::Width(weight) => weight.get(),
        }
    }

    /// The choice `text` names: a layer's name, or a width in millimetres.
    pub fn parse(text: &str) -> Result<LineChoice, String> {
        let text = text.trim();
        if let Some(pen) = Pen::named(text) {
            return Ok(LineChoice::Pen(pen));
        }
        Weight::parse(text).map(LineChoice::Width).map_err(|why| format!("a line is one of {} or a width: {why}", Pen::NAMES.join(", ")))
    }
}

#[cfg(test)]
#[path = "line_tests.rs"]
mod tests;
