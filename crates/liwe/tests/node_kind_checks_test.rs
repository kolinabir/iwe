use indoc::indoc;
use liwe::graph::{Graph, GraphContext};
use liwe::model::config::MarkdownOptions;
use liwe::model::node::{Node, NodeIter};
use liwe::state::from_indoc;

// The kind checks on a graph pointer are shortcuts over `node()`; they must agree with it.
#[test]
fn graph_pointer_kind_checks_match_node() {
    let graph = Graph::import(
        &from_indoc(indoc! {"
            # A

            ## Sub

            - item

              ### Header inside item

              text
            - [ ] task
              1. nested
            1. ordered

            > quote

            ```rust
            code
            ```
            _
            # B

            [A](a)
        "}),
        MarkdownOptions::default(),
        None,
    );

    let ids = graph.node_ids();
    assert!(!ids.is_empty());
    let graph = &graph;
    for id in ids {
        let p = graph.node(id);
        let n = p.node();
        assert_eq!(
            p.is_document(),
            matches!(n, Some(Node::Document(_, _))),
            "{id}"
        );
        assert_eq!(
            p.is_section(),
            matches!(n, Some(Node::Section(_, _))),
            "{id}"
        );
        assert_eq!(
            p.is_bullet_list(),
            matches!(n, Some(Node::BulletList())),
            "{id}"
        );
        assert_eq!(
            p.is_ordered_list(),
            matches!(n, Some(Node::OrderedList(_))),
            "{id}"
        );
    }
}
