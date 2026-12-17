//! A glTF scene's nodes, parents first: in the file's order when every
//! child already comes after its parent (as Sculta writes them, so a
//! node's place is its glTF index's), else depth first from the roots.

use crate::Node;

/// The default scene's nodes (or the first scene's), and each glTF
/// node's place among them (None: not in the scene).
pub(crate) fn read(doc: &gltf::Document) -> Result<(Vec<Node>, Vec<Option<usize>>), String> {
    let scene = doc
        .default_scene()
        .or_else(|| doc.scenes().next())
        .ok_or("no scene to draw")?;
    // (glTF index, parent's glTF index), depth first
    let mut found: Vec<(usize, Option<usize>)> = Vec::new();
    let mut stack: Vec<(gltf::Node, Option<usize>)> = scene.nodes().map(|n| (n, None)).collect();
    stack.reverse();
    while let Some((node, parent)) = stack.pop() {
        if found.iter().any(|f| f.0 == node.index()) {
            return Err(format!("node {} is reached twice", node.index()));
        }
        found.push((node.index(), parent));
        let first = stack.len();
        stack.extend(node.children().map(|c| (c, Some(node.index()))));
        stack[first..].reverse();
    }
    if found.iter().all(|&(k, p)| p.is_none_or(|p| p < k)) {
        found.sort_by_key(|f| f.0);
    }
    let place = |k: usize| {
        found
            .iter()
            .position(|f| f.0 == k)
            .map_or(0, |i| i as i64 + 1)
    };
    let nodes: Vec<gltf::Node> = doc.nodes().collect();
    let places = (0..nodes.len())
        .map(|k| found.iter().position(|f| f.0 == k))
        .collect();
    let read = found
        .iter()
        .map(|&(k, parent)| node(&nodes[k], parent.map_or(0, place)))
        .collect();
    Ok((read, places))
}

/// One node as read, its parent already placed.
fn node(n: &gltf::Node, parent: i64) -> Node {
    let (t, q, s) = n.transform().decomposed();
    Node {
        name: n.name().unwrap_or("").to_string(),
        parent,
        mesh: n.mesh().map(|m| m.index()),
        skin: n.skin().map(|s| s.index()),
        rest: [
            t[0], t[1], t[2], q[0], q[1], q[2], q[3], s[0], s[1], s[2], 1.0, 1.0, 1.0,
        ],
    }
}
