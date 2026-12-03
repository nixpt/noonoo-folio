//! The book's examples. Each is a real function: the book shows its source
//! and the text it returns when the book is built, so they cannot drift from
//! the API they describe. The tests run every one.

mod css;
mod formats;
mod pipeline;
mod selectors;
mod tree;

/// A sample: its name, its source text, and the function that runs it.
pub struct Sample {
    /// The name chapters use: `{{sample:name}}`.
    pub name: &'static str,
    /// The source shown in the book.
    pub source: &'static str,
    /// Runs the sample and returns what it prints.
    pub run: fn() -> String,
}

/// Every sample in the book.
pub const SAMPLES: &[Sample] = &[
    Sample {
        name: "pipeline",
        source: include_str!("pipeline.rs"),
        run: pipeline::run,
    },
    Sample {
        name: "tree",
        source: include_str!("tree.rs"),
        run: tree::run,
    },
    Sample {
        name: "css",
        source: include_str!("css.rs"),
        run: css::run,
    },
    Sample {
        name: "selectors",
        source: include_str!("selectors.rs"),
        run: selectors::run,
    },
    Sample {
        name: "formats",
        source: include_str!("formats.rs"),
        run: formats::run,
    },
];
