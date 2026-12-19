use tree_sitter::Node;

pub(super) fn silent(node: Node<'_>, text: &str) -> bool {
    if !matches!(node.kind(), "arrow_function" | "function_expression") {
        return false;
    }
    rejection_position(node, text).is_some_and(|argument| argument == node)
        && node.child_by_field_name("body").is_some_and(empty_body)
}

fn rejection_position<'a>(node: Node<'a>, text: &str) -> Option<Node<'a>> {
    let arguments = node.parent()?;
    let call = arguments.parent()?;
    if call.kind() != "call_expression" {
        return None;
    }
    let position = rejection_index(call, text)?;
    let mut cursor = arguments.walk();
    arguments
        .named_children(&mut cursor)
        .filter(|child| !child.is_extra())
        .take_while(|child| child.kind() != "spread_element")
        .nth(position)
}

fn rejection_index(call: Node<'_>, text: &str) -> Option<usize> {
    let callee = call.child_by_field_name("function")?;
    let property = callee.child_by_field_name("property")?;
    match text.get(property.byte_range())? {
        "catch" => Some(0),
        "then" => Some(1),
        _ => None,
    }
}

fn empty_body(body: Node<'_>) -> bool {
    if body.kind() != "statement_block" {
        return empty_value(body);
    }
    let mut cursor = body.walk();
    let mut statements = body
        .named_children(&mut cursor)
        .filter(|node| !node.is_extra());
    let Some(statement) = statements.next() else {
        return true;
    };
    if statement.kind() != "return_statement" || statements.next().is_some() {
        return false;
    }
    let mut returned = statement.walk();
    statement
        .named_children(&mut returned)
        .find(|node| !node.is_extra())
        .is_none_or(empty_value)
}

fn empty_value(value: Node<'_>) -> bool {
    match value.kind() {
        "null" | "undefined" => true,
        "array" => {
            let mut cursor = value.walk();
            value
                .children(&mut cursor)
                .all(|item| matches!(item.kind(), "[" | "]" | "comment"))
        }
        _ => false,
    }
}
