use tree_sitter::Node;

use crate::{
    analyzers::{
        Analyzer, AnalyzerError, SourceFacts,
        vocabulary::{
            Argument, Assertion, Callee, Cognition, Condition, ErrorHandler, Focus,
            TestDeclaration, Vocabulary, is_else_if, literal_value, opens_operator_sequence,
            plain_path,
        },
    },
    facts::CommentKind,
    source::SourceFile,
};

pub(super) struct Rust;

impl Analyzer for Rust {
    fn analyze(&self, source: &SourceFile) -> Result<SourceFacts, AnalyzerError> {
        super::analyze_with(source, tree_sitter_rust::LANGUAGE.into(), VOCABULARY)
    }
}

const VOCABULARY: Vocabulary = Vocabulary {
    is_function,
    is_nesting,
    is_block,
    is_conditional,
    is_decision,
    is_return,
    is_placeholder,
    is_receiver,
    is_abstract,
    callee,
    error_handler,
    condition,
    cognition,
    is_access,
    direct_path,
    argument,
    literal,
    properties: super::vocabulary::no_properties,
    elements: super::vocabulary::no_elements,
    has_type_arguments: super::vocabulary::no_type_arguments,
    test,
    assertion,
    import,
    comment_kind,
    is_lint_attribute,
    has_implicit_tail_return,
};

fn is_function(kind: &str) -> bool {
    matches!(kind, "closure_expression" | "function_item")
}

fn is_nesting(kind: &str) -> bool {
    matches!(
        kind,
        "for_expression"
            | "if_expression"
            | "loop_expression"
            | "match_expression"
            | "while_expression"
    )
}

fn is_block(kind: &str) -> bool {
    kind == "block"
}

fn is_conditional(kind: &str) -> bool {
    kind == "if_expression"
}

fn callee(node: Node<'_>) -> Option<Callee<'_>> {
    let is_macro = match node.kind() {
        "call_expression" => false,
        "macro_invocation" => true,
        _ => return None,
    };
    let field = if is_macro { "macro" } else { "function" };

    node.child_by_field_name(field)
        .map(|node| Callee { node, is_macro })
}

fn error_handler(_node: Node<'_>) -> Option<ErrorHandler<'_>> {
    None
}

fn condition(node: Node<'_>) -> Option<Condition<'_>> {
    let condition = match node.kind() {
        "if_expression" | "while_expression" => node.child_by_field_name("condition")?,
        _ => return None,
    };

    Some(Condition {
        node: condition,
        operator_count: count_condition_operators(condition),
    })
}

fn cognition(node: Node<'_>) -> Option<Cognition> {
    match node.kind() {
        "if_expression" if is_else_if(node) => Some(Cognition::Hybrid),
        "if_expression" | "match_expression" | "for_expression" | "while_expression"
        | "loop_expression" => Some(Cognition::Structural),
        "let_declaration" => is_refutable_let(node).then_some(Cognition::Structural),
        "else_clause" if holds_an_if(node) => None,
        "else_clause" => Some(Cognition::Hybrid),
        "binary_expression" if opens_operator_sequence(node) => Some(Cognition::Fundamental),
        _ => None,
    }
}

fn holds_an_if(node: Node<'_>) -> bool {
    let mut cursor = node.walk();

    node.named_children(&mut cursor)
        .any(|child| child.kind() == "if_expression")
}

fn count_condition_operators(node: Node<'_>) -> u32 {
    let is_logical_operator = node.kind() == "binary_expression"
        && node
            .child_by_field_name("operator")
            .is_some_and(|operator| matches!(operator.kind(), "&&" | "||"));

    let mut cursor = node.walk();
    let children = node
        .children(&mut cursor)
        .filter(|child| !is_function(child.kind()))
        .map(count_condition_operators)
        .sum::<u32>();

    u32::from(is_logical_operator) + children
}

fn import(node: Node<'_>) -> Option<Node<'_>> {
    match node.kind() {
        "use_declaration" => spelled_path(node.child_by_field_name("argument")?),
        "extern_crate_declaration" => node.child_by_field_name("name"),
        _ => None,
    }
}

fn spelled_path(argument: Node<'_>) -> Option<Node<'_>> {
    match argument.kind() {
        "scoped_use_list" | "use_as_clause" => argument.child_by_field_name("path"),
        "use_list" => None,
        _ => Some(argument),
    }
}

fn direct_path(text: &str) -> Option<String> {
    plain_path(text)
}

fn test<'tree>(node: Node<'tree>, source: &str) -> Option<TestDeclaration<'tree>> {
    if node.kind() != "function_item" {
        return None;
    }

    let attributes = preceding_attributes(node, source);
    let marker = attributes
        .iter()
        .find(|(name, _)| name.rsplit("::").next() == Some("test"))?;
    let skipped = attributes.iter().any(|(name, _)| *name == "ignore");

    Some(TestDeclaration {
        node,
        name: node.child_by_field_name("name"),
        marker: marker.1,
        focus: if skipped {
            Focus::Skipped
        } else {
            Focus::Ordinary
        },
    })
}

fn preceding_attributes<'tree, 'source>(
    node: Node<'tree>,
    source: &'source str,
) -> Vec<(&'source str, Node<'tree>)> {
    let mut attributes = Vec::new();
    let mut previous = node.prev_named_sibling();

    while let Some(item) = previous {
        if item.kind() != "attribute_item" {
            break;
        }

        if let Some(attribute) = item.named_child(0)
            && let Some(text) = source.get(attribute.byte_range())
        {
            attributes.push((text, attribute));
        }

        previous = item.prev_named_sibling();
    }

    attributes
}

fn argument(node: Node<'_>) -> Option<Argument<'_>> {
    Some(Argument {
        name: None,
        value: node,
    })
}

const ASSERTIONS: [&str; 6] = [
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
];

fn assertion<'tree>(node: Node<'tree>, source: &str) -> Option<Assertion<'tree>> {
    if node.kind() == "function_item" {
        return panicking_assertion(node, source);
    }

    if node.kind() != "macro_invocation" {
        return None;
    }

    let name = node.child_by_field_name("macro")?;
    let text = source.get(name.byte_range())?;

    ASSERTIONS.contains(&text).then(|| Assertion {
        node,
        name: text.to_owned(),
        is_macro: true,
        operands: macro_operands(node),
    })
}

fn panicking_assertion<'tree>(node: Node<'tree>, source: &str) -> Option<Assertion<'tree>> {
    preceding_attributes(node, source)
        .iter()
        .any(|(name, _)| name.split('(').next() == Some("should_panic"))
        .then(|| Assertion {
            node,
            name: "should_panic".to_owned(),
            is_macro: false,
            operands: 0,
        })
}

fn macro_operands(node: Node<'_>) -> usize {
    let mut children = node.walk();
    let Some(tree) = node
        .children(&mut children)
        .find(|child| child.kind() == "token_tree")
    else {
        return 0;
    };
    let mut tokens = tree.walk();
    let kinds: Vec<&str> = tree
        .children(&mut tokens)
        .map(|token| token.kind())
        .filter(|kind| !matches!(*kind, "(" | ")" | "[" | "]" | "{" | "}"))
        .collect();
    let Some(last) = kinds.last() else {
        return 0;
    };

    separators(&kinds) + usize::from(*last != ",")
}

fn separators(kinds: &[&str]) -> usize {
    let mut depth = 0_usize;
    let mut separators = 0;

    for (index, kind) in kinds.iter().enumerate() {
        match *kind {
            "<" if depth > 0
                || index.checked_sub(1).map(|previous| kinds[previous]) == Some("::") =>
            {
                depth += 1;
            }
            ">" => depth = depth.saturating_sub(1),
            ">>" => depth = depth.saturating_sub(2),
            "," if depth == 0 => separators += 1,
            _ => {}
        }
    }

    separators
}

fn literal(node: Node<'_>, source: &str) -> Option<String> {
    match node.kind() {
        "string_literal" | "raw_string_literal" => {
            Some(literal_value(node, source, "string_content"))
        }
        "integer_literal" | "float_literal" | "boolean_literal" | "char_literal" => {
            Some(source.get(node.byte_range())?.to_owned())
        }
        _ => None,
    }
}

fn is_access(_kind: &str) -> bool {
    false
}

fn is_decision(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "for_expression"
            | "if_expression"
            | "match_expression"
            | "try_expression"
            | "while_expression"
    ) || is_match_guard(node)
        || is_refutable_let(node)
}

fn is_match_guard(node: Node<'_>) -> bool {
    node.kind() == "match_pattern" && node.child_by_field_name("condition").is_some()
}

fn is_refutable_let(node: Node<'_>) -> bool {
    node.kind() == "let_declaration" && node.child_by_field_name("alternative").is_some()
}

fn is_return(kind: &str) -> bool {
    matches!(kind, "return_expression" | "try_expression")
}

fn is_placeholder(_kind: &str, _text: &str) -> bool {
    false
}

fn is_receiver(kind: &str, _text: &str) -> bool {
    kind == "self_parameter"
}

fn is_abstract(_node: Node<'_>, _source: &str) -> bool {
    false
}

const COMMENT_PREFIXES: [(&str, CommentKind); 7] = [
    ("///", CommentKind::Doc),
    ("//!", CommentKind::Doc),
    ("//", CommentKind::Line),
    ("/**/", CommentKind::Block),
    ("/**", CommentKind::Doc),
    ("/*!", CommentKind::Doc),
    ("/*", CommentKind::Block),
];

fn comment_kind(node: Node<'_>, source: &str) -> Option<CommentKind> {
    super::vocabulary::prefixed_comment(node, source, &COMMENT_PREFIXES)
}

const SILENCING_LEVELS: [&str; 2] = ["allow", "expect"];

fn is_lint_attribute(node: Node<'_>, source: &str) -> bool {
    node.kind() == "identifier"
        && source
            .get(node.byte_range())
            .is_some_and(|text| SILENCING_LEVELS.contains(&text))
        && (names_attribute(node) || is_conditional_attribute(node, source))
}

fn names_attribute(node: Node<'_>) -> bool {
    node.parent()
        .is_some_and(|parent| parent.kind() == "attribute" && parent.named_child(0) == Some(node))
}

fn is_conditional_attribute(node: Node<'_>, source: &str) -> bool {
    let Some(arguments) = node.parent() else {
        return false;
    };
    let Some(attribute) = arguments.parent() else {
        return false;
    };
    let path = attribute
        .named_child(0)
        .and_then(|path| source.get(path.byte_range()));

    attribute.kind() == "attribute"
        && path == Some("cfg_attr")
        && node
            .next_named_sibling()
            .is_some_and(|next| next.kind() == "token_tree")
}

fn has_implicit_tail_return(node: Node<'_>) -> bool {
    let Some(body) = node.child_by_field_name("body") else {
        return false;
    };

    if body.kind() != "block" {
        return true;
    }

    let mut cursor = body.walk();

    body.named_children(&mut cursor)
        .filter(|child| !child.is_extra())
        .last()
        .is_some_and(|last| !is_statement(last.kind()))
}

fn is_statement(kind: &str) -> bool {
    matches!(
        kind,
        "empty_statement" | "expression_statement" | "let_declaration"
    ) || kind.ends_with("_item")
}
