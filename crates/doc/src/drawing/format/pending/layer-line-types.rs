//! A drawing may save `"line_types"`: a line type (`continuous`, `dashed`, `dotted`, `chain` or
//! `double_chain`) for any of its layers of lines, by the names `"line_weights"` uses. Older drawings
//! have no such key and draw each line in the type it always had, so nothing in them is rewritten.
//!
//! The last release does not know the key: it opens a drawing that has it with a warning about the
//! newer format, keeps it through a save, and draws the lines in the types it always did.
