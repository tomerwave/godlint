use tree_sitter::Node;

use crate::{
    analyzers::{AnalyzerError, node_range, vocabulary::Vocabulary},
    facts::{CommentFact, LintAttributeFact},
    source::SourceFile,
};

pub(super) fn comment_fact(
    node: Node<'_>,
    source: &SourceFile,
    vocabulary: &Vocabulary,
) -> Result<Option<CommentFact>, AnalyzerError> {
    let Some(kind) = (vocabulary.comment_kind)(node, source.source()) else {
        return Ok(None);
    };
    let range = node_range(node, source)?;

    Ok(Some(CommentFact::new(source.clone(), range, kind)))
}

pub(super) fn lint_attribute_fact(
    node: Node<'_>,
    source: &SourceFile,
    vocabulary: &Vocabulary,
) -> Result<Option<LintAttributeFact>, AnalyzerError> {
    if !(vocabulary.is_lint_attribute)(node, source.source()) {
        return Ok(None);
    }

    let range = node_range(node, source)?;

    Ok(Some(LintAttributeFact::new(source.clone(), range)))
}
