//! D6 plugin rendering: the declarative JSON tree a plugin's tab or widget is drawn from, and the
//! focus order inside it.
//!
//! The plugin only marks which nodes can be focused; the host decides the order (D6, CONTRACT §1.7).
//! A view the hub marked unavailable, or one with no root, is shown as unavailable rather than as a
//! blank page - the content rows and any playback carry on unaffected.

use hes_client::{ActionNode, PluginNode, PluginView};

/// One focusable node the host can land on, in draw order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusNode {
    pub id: String,
    pub label: String,
}

/// Whether the host can draw this view at all.
pub fn usable(view: &PluginView) -> bool {
    view.unavailable.is_none() && view.root.is_some()
}

/// The focus order: a depth-first walk in draw order, keeping only the nodes the plugin marked
/// focusable. An `ActionNode` without an id cannot be sent back to the hub, so it is skipped.
pub fn focus_order(root: &PluginNode) -> Vec<FocusNode> {
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

fn walk(node: &PluginNode, out: &mut Vec<FocusNode>) {
    match node {
        PluginNode::Text(_) | PluginNode::Image(_) | PluginNode::Badge(_) => {}
        PluginNode::Row(container) | PluginNode::Column(container) => {
            for child in &container.children {
                walk(child, out);
            }
        }
        PluginNode::List(list) => {
            for child in &list.children {
                walk(child, out);
            }
        }
        PluginNode::Action(action) => push_action(action, out),
    }
}

fn push_action(action: &ActionNode, out: &mut Vec<FocusNode>) {
    if !action.focusable || action.id.is_empty() {
        return;
    }
    out.push(FocusNode { id: action.id.clone(), label: action.label.clone() });
}

/// Where the focus lands when the view arrives: the first node the plugin marked focusable. `None`
/// when the host cannot draw the view at all, or when the plugin marked nothing focusable - then
/// the screen has no focus to report and prints no `shell:focus` line for it.
pub fn initial_focus(view: &PluginView) -> Option<usize> {
    if !usable(view) {
        return None;
    }
    let order = focus_order(view.root.as_ref()?);
    if order.is_empty() {
        None
    } else {
        Some(0)
    }
}

/// Moves the focus index inside a plugin view: clamped at both ends, `None` when there is nothing
/// focusable to move between.
pub fn step_focus(order: &[FocusNode], current: Option<usize>, delta: i32) -> Option<usize> {
    if order.is_empty() {
        return None;
    }
    let last = order.len() - 1;
    let next = match current {
        None => 0,
        Some(index) => {
            let moved = index as i32 + delta;
            moved.clamp(0, last as i32) as usize
        }
    };
    Some(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hes_client::{ContainerNode, TextNode};

    /// The hub's own example plugins (`apps/hub/plugins/examples`) must parse into `PluginNode` -
    /// they are what a real hub serves for `/v1/plugins/<id>/view`.
    #[test]
    fn the_hubs_example_views_parse_into_the_node_tree() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../apps/hub/plugins/examples");
        for (file, expected_title) in [
            // R4 #54: the hub's example plugins are English now - they were the two Chinese
            // strings left in an English UI, and design flagged the tab title.
            ("reminders/view.widget.json", "Reminders"),
            ("library-tab/view.tab.json", "Library"),
        ] {
            let Ok(text) = std::fs::read_to_string(root.join(file)) else {
                continue; // the examples are optional for a standalone checkout
            };
            // The example files are the view body (`title` + `root`); the hub adds `pluginId`.
            let body: serde_json::Value =
                serde_json::from_str(&text).unwrap_or_else(|error| panic!("{file}: {error}"));
            let wrapped = serde_json::json!({
                "pluginId": "example",
                "title": body["title"],
                "root": body["root"],
            });
            let view: PluginView = serde_json::from_value(wrapped)
                .unwrap_or_else(|error| panic!("{file}: {error}"));
            assert_eq!(view.title, expected_title, "{file}");
            let node = view.root.unwrap_or_else(|| panic!("{file}: no root"));
            let children = match node {
                PluginNode::Column(container) | PluginNode::Row(container) => container.children,
                other => panic!("{file}: unexpected root {other:?}"),
            };
            assert!(!children.is_empty(), "{file}: the root row/column has children");
            assert!(
                children.iter().all(|child| matches!(child, PluginNode::Text(_))),
                "{file}: both examples are text nodes"
            );
        }
    }

    fn view(root: Option<PluginNode>, unavailable: Option<&str>) -> PluginView {
        PluginView {
            plugin_id: "clock".into(),
            title: "Clock".into(),
            root,
            unavailable: unavailable.map(String::from),
        }
    }

    fn action(id: &str, focusable: bool) -> PluginNode {
        PluginNode::Action(ActionNode {
            id: id.into(),
            label: format!("label-{id}"),
            focusable,
        })
    }

    #[test]
    fn the_host_walks_the_tree_in_draw_order_and_takes_only_focusable_nodes() {
        let root = PluginNode::Column(ContainerNode {
            gap: None,
            children: vec![
                PluginNode::Text(TextNode { text: "17:00".into(), style: Default::default() }),
                PluginNode::Row(ContainerNode {
                    gap: None,
                    children: vec![action("a", true), action("b", false)],
                }),
                PluginNode::List(hes_client::ListNode {
                    children: vec![action("c", true), PluginNode::Badge(Default::default())],
                    direction: Default::default(),
                }),
            ],
        });
        let order = focus_order(&root);
        assert_eq!(order.iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), vec!["a", "c"]);
        assert_eq!(order[0].label, "label-a");
    }

    #[test]
    fn the_focus_lands_on_the_first_focusable_node_when_the_view_arrives() {
        let root = PluginNode::Column(ContainerNode {
            gap: None,
            children: vec![
                PluginNode::Text(TextNode { text: "全部影片".into(), style: Default::default() }),
                action("a", true),
                action("b", true),
            ],
        });
        assert_eq!(initial_focus(&view(Some(root), None)), Some(0));

        // Nothing focusable: the screen shows no focus mark and reports no focus at all.
        let nothing = PluginNode::Column(ContainerNode {
            gap: None,
            children: vec![PluginNode::Text(TextNode::default()), action("a", false)],
        });
        assert_eq!(initial_focus(&view(Some(nothing), None)), None);
        // A view the hub could not render has no focus either.
        assert_eq!(initial_focus(&view(None, Some("manifest is not valid"))), None);
        assert_eq!(initial_focus(&view(None, None)), None);
    }

    #[test]
    fn focus_steps_stop_at_the_ends_and_do_nothing_on_an_empty_view() {
        let root = PluginNode::Column(ContainerNode {
            gap: None,
            children: vec![action("a", true), action("b", true)],
        });
        let order = focus_order(&root);
        assert_eq!(step_focus(&order, None, 1), Some(0));
        assert_eq!(step_focus(&order, Some(0), 1), Some(1));
        assert_eq!(step_focus(&order, Some(1), 1), Some(1));
        assert_eq!(step_focus(&order, Some(0), -1), Some(0));
        assert_eq!(step_focus(&[], None, 1), None);
    }

    #[test]
    fn a_view_the_hub_could_not_render_is_not_usable() {
        let broken = view(None, Some("manifest is not valid"));
        assert!(!usable(&broken));
        let no_root = view(None, None);
        assert!(!usable(&no_root));
        assert!(usable(&view(Some(PluginNode::Text(TextNode::default())), None)));
    }
}
