//! `"line_weights"` of a drawing, and of each of its sheets, may name six more layers: `thread`
//! (threads' thin lines), `reference` (reference parts), `notes` (notes, balloons, revision tags),
//! `symbol` (welds, feature control frames, placed symbols), `title_block` (the borders and title
//! block) and `table`. A sheet sketch's `"weights"` may name them too. Older drawings name none of
//! them and draw exactly as before: notes keep the `dimension` weight until they have their own, so
//! nothing in them is rewritten.
//!
//! A release that knows `line_weights` but not these layers can't read a drawing whose own weights
//! name one: it says a newer SolidCraft saved it. A sheet or a sheet sketch that names one is set
//! aside there and kept through a save, with whatever stands on that sheet or depends on it.
