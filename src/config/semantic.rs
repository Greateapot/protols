use async_lsp::lsp_types::{SemanticTokenModifier, SemanticTokenType, SemanticTokensLegend};

pub struct SemanticConfig {
    pub legend: SemanticTokensLegend,
}

impl SemanticConfig {
    pub fn new() -> Self {
        Self {
            legend: SemanticTokensLegend {
                token_types: vec![
                    SemanticTokenType::NAMESPACE,   // 0
                    SemanticTokenType::TYPE,        // 1
                    SemanticTokenType::PROPERTY,    // 2
                    SemanticTokenType::VARIABLE,    // 3
                    SemanticTokenType::METHOD,      // 4
                    SemanticTokenType::KEYWORD,     // 5
                    SemanticTokenType::STRING,      // 6
                    SemanticTokenType::NUMBER,      // 7
                    SemanticTokenType::COMMENT,     // 8
                    SemanticTokenType::OPERATOR,    // 9
                    SemanticTokenType::ENUM_MEMBER, // 10
                ],

                token_modifiers: vec![
                    SemanticTokenModifier::READONLY,        // 0b_0000_0000_0000_0001
                    SemanticTokenModifier::DEFAULT_LIBRARY, // 0b_0000_0000_0000_0010
                    SemanticTokenModifier::MODIFICATION,    // 0b_0000_0000_0000_0100
                    SemanticTokenModifier::DECLARATION,     // 0b_0000_0000_0000_1000
                    SemanticTokenModifier::DEFINITION,      // 0b_0000_0000_0001_0000
                ],
            },
        }
    }

    /// Maps tree-sitter highlight captures to the semantic-token legend.
    ///
    /// Returns:
    /// (token_type_index, token_modifiers_bitset)
    pub fn resolve_token(&self, capture: &str) -> Option<(u32, u32)> {
        const READONLY: u32 = 1 << 0;
        const DEFAULT_LIBRARY: u32 = 1 << 1;
        const MODIFICATION: u32 = 1 << 2;
        const DECLARATION: u32 = 1 << 3;
        const DEFINITION: u32 = 1 << 4;

        Some(match capture {
            "module" => (0, 0),
            "type" => (1, 0),
            "type.builtin" => (1, DEFAULT_LIBRARY),
            "property" => (2, DEFINITION),
            "variable" => (3, 0),
            "variable.member" => (2, 0),
            "function.method" => (4, 0),
            "keyword" | "keyword.directive" | "keyword.function" | "keyword.return"
            | "keyword.import" => (5, 0),
            "keyword.type" => (5, DECLARATION),
            "keyword.modifier" => (5, MODIFICATION),
            "string" | "string.escape" | "string.special.path" | "string.special.symbol" => (6, 0),
            "number" | "number.float" => (7, 0),
            "comment" | "spell" => (8, 0),
            "operator" => (9, 0),
            "constant" => (10, READONLY),
            _ => return None, // 'punctuation.*' & 'boolean' skipped
        })
    }
}
