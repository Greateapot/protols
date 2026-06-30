use std::sync::OnceLock;

use tree_sitter::{Language, Query, QueryCursor};

/// All Tree-sitter queries used by protols.
///
/// Queries are compiled once and reused for the entire lifetime
/// of the language server.
pub struct Queries {
    pub highlights: Query,
    // pub folds: Query,
    // pub indents: Query,
    // pub injections: Query,
}

impl Queries {
    pub fn highlight_name(&self, index: u32) -> &str {
        self.highlights.capture_names()[index as usize]
    }
}

static QUERIES: OnceLock<Queries> = OnceLock::new();

pub fn queries() -> &'static Queries {
    QUERIES.get_or_init(|| {
        let language: Language = tree_sitter_proto::LANGUAGE.into();

        Queries {
            highlights: Query::new(
                &language,
                include_str!("../../vendor/tree-sitter-proto/queries/highlights.scm"),
            )
            .expect("invalid highlights.scm"),
            // folds: Query::new(
            //     &language,
            //     include_str!("../../vendor/tree-sitter-proto/queries/folds.scm"),
            // )
            // .expect("invalid folds.scm"),

            // indents: Query::new(
            //     &language,
            //     include_str!("../../vendor/tree-sitter-proto/queries/indents.scm"),
            // )
            // .expect("invalid indents.scm"),

            // injections: Query::new(
            //     &language,
            //     include_str!("../../vendor/tree-sitter-proto/queries/injections.scm"),
            // )
            // .expect("invalid injections.scm"),
        }
    })
}

/// Creates a fresh QueryCursor.
///
/// QueryCursor is stateful and therefore should not be shared.
#[inline]
pub fn cursor() -> QueryCursor {
    QueryCursor::new()
}

#[inline]
pub fn highlights() -> &'static Query {
    &queries().highlights
}

// #[inline]
// pub fn folds() -> &'static Query {
//     &queries().folds
// }

// #[inline]
// pub fn indents() -> &'static Query {
//     &queries().indents
// }

// #[inline]
// pub fn injections() -> &'static Query {
//     &queries().injections
// }
