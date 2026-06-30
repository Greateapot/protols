use async_lsp::lsp_types::{Range, SemanticToken, SemanticTokens};
use tree_sitter::{Point, QueryCapture, StreamingIterator};

use crate::{config::semantic::SemanticConfig, parser::queries};

use super::ParsedTree;

impl ParsedTree {
    pub fn get_semantic_tokens(&self, content: &str, legend: &SemanticConfig) -> SemanticTokens {
        SemanticTokens {
            result_id: None,
            data: self.collect_semantic_tokens(content, legend, None),
        }
    }

    pub fn get_semantic_tokens_range(
        &self,
        content: &str,
        legend: &SemanticConfig,
        range: Range,
    ) -> SemanticTokens {
        SemanticTokens {
            result_id: None,
            data: self.collect_semantic_tokens(content, legend, Some(range)),
        }
    }

    fn collect_semantic_tokens(
        &self,
        content: &str,
        legend: &SemanticConfig,
        range: Option<Range>,
    ) -> Vec<SemanticToken> {
        let source = content.as_bytes();

        let mut cursor = queries::cursor();

        if let Some(range) = range {
            cursor.set_point_range(
                Point {
                    row: range.start.line as usize,
                    column: range.start.character as usize,
                }..Point {
                    row: range.end.line as usize,
                    column: range.end.character as usize,
                },
            );
        }

        let mut matches = cursor.matches(queries::highlights(), self.tree.root_node(), source);

        let mut tokens = Vec::new();

        let mut previous_line = 0u32;
        let mut previous_start = 0u32;

        while let Some(m) = matches.next() {
            for capture in m.captures {
                if let Some(token) =
                    self.capture_to_token(capture, legend, &mut previous_line, &mut previous_start)
                {
                    tokens.push(token);
                }
            }
        }

        tokens
    }

    fn capture_to_token(
        &self,
        capture: &QueryCapture,
        legend: &SemanticConfig,
        previous_line: &mut u32,
        previous_start: &mut u32,
    ) -> Option<SemanticToken> {
        let node = capture.node;

        if node.start_position().row != node.end_position().row {
            // LSP semantic tokens cannot span multiple lines.
            return None;
        }

        let capture_name = queries::queries().highlight_name(capture.index);

        let (token_type, modifiers) = legend.resolve_token(capture_name)?;

        let start = node.start_position();
        let end = node.end_position();

        let line = start.row as u32;
        let column = start.column as u32;
        let length = (end.column - start.column) as u32;

        let delta_line = line - *previous_line;
        let delta_start = if delta_line == 0 {
            column - *previous_start
        } else {
            column
        };

        *previous_line = line;
        *previous_start = column;

        Some(SemanticToken {
            delta_line,
            delta_start,
            length,
            token_type,
            token_modifiers_bitset: modifiers,
        })
    }
}

#[cfg(test)]
mod test {
    use async_lsp::lsp_types::{Position, Range, Url};
    use insta::assert_yaml_snapshot;

    use crate::config::semantic::SemanticConfig;
    use crate::parser::ProtoParser;

    #[test]
    fn test_semantic_declarations() {
        let legend = SemanticConfig::new();
        let uri: Url = "file://foo/bar.proto".parse().unwrap();
        let contents = include_str!("input/test_semantic_declarations.proto");
        let tree = ProtoParser::new().parse(uri, contents).unwrap();

        assert_yaml_snapshot!(tree.get_semantic_tokens(contents, &legend));
    }

    #[test]
    fn test_semantic_extensions() {
        let legend = SemanticConfig::new();
        let uri: Url = "file://foo/bar.proto".parse().unwrap();
        let contents = include_str!("input/test_semantic_extensions.proto");
        let tree = ProtoParser::new().parse(uri, contents).unwrap();

        assert_yaml_snapshot!(tree.get_semantic_tokens(contents, &legend));
    }

    #[test]
    fn test_semantic_fields() {
        let legend = SemanticConfig::new();
        let uri: Url = "file://foo/bar.proto".parse().unwrap();
        let contents = include_str!("input/test_semantic_fields.proto");
        let tree = ProtoParser::new().parse(uri, contents).unwrap();

        assert_yaml_snapshot!(tree.get_semantic_tokens(contents, &legend));
    }

    #[test]
    fn test_semantic_options() {
        let legend = SemanticConfig::new();
        let uri: Url = "file://foo/bar.proto".parse().unwrap();
        let contents = include_str!("input/test_semantic_options.proto");
        let tree = ProtoParser::new().parse(uri, contents).unwrap();

        assert_yaml_snapshot!(tree.get_semantic_tokens(contents, &legend));
    }

    #[test]
    fn test_semantic_range() {
        let legend = SemanticConfig::new();
        let uri: Url = "file://foo/bar.proto".parse().unwrap();
        let contents = include_str!("input/test_semantic_declarations.proto");
        let tree = ProtoParser::new().parse(uri, contents).unwrap();

        let range = Range {
            start: Position {
                line: 10,
                character: 0,
            },
            end: Position {
                line: 25,
                character: 0,
            },
        };

        assert_yaml_snapshot!(tree.get_semantic_tokens_range(contents, &legend, range));
    }
}
