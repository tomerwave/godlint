use tree_sitter::Node;

use super::vocabulary::{self, Argument, Vocabulary};
use crate::{facts::CallArgument, source::SourceFile};

pub(super) fn call_arguments(
    node: Node<'_>,
    source: &SourceFile,
    vocabulary: &Vocabulary,
) -> Vec<CallArgument> {
    let Some(arguments) = node.child_by_field_name("arguments") else {
        return Vec::new();
    };
    let mut cursor = arguments.walk();

    arguments
        .named_children(&mut cursor)
        .filter(|argument| !argument.is_extra())
        .filter_map(|argument| call_argument(argument, source, vocabulary))
        .collect()
}

fn call_argument(
    node: Node<'_>,
    source: &SourceFile,
    vocabulary: &Vocabulary,
) -> Option<CallArgument> {
    (vocabulary.argument)(node).map(|argument| read_argument(argument, source, vocabulary))
}

fn read_argument(
    argument: Argument<'_>,
    source: &SourceFile,
    vocabulary: &Vocabulary,
) -> CallArgument {
    CallArgument {
        name: argument
            .name
            .and_then(|name| source.source().get(name.byte_range()))
            .map(str::to_owned),
        literal: (vocabulary.literal)(argument.value, source.source()),
        is_boolean: vocabulary::is_boolean_literal(argument.value),
        properties: (vocabulary.properties)(argument.value).map(|properties| {
            properties
                .into_iter()
                .map(|property| read_argument(property, source, vocabulary))
                .collect()
        }),
        elements: (vocabulary.elements)(argument.value).map(|elements| {
            elements
                .into_iter()
                .map(|element| read_argument(element, source, vocabulary))
                .collect()
        }),
    }
}
