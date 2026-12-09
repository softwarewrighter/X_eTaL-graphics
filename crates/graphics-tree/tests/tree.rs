//! Making and posing trees: parts carried by their parents, rows and
//! angles checked with messages.

use graphics_tree::{JOINT_FLOATS, Tree, split_rows};

/// A row at x y z with no turn, scale 1, white.
fn at(x: f64, y: f64, z: f64) -> [f64; 13] {
    [x, y, z, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]
}

fn rows(list: &[[f64; 13]]) -> Vec<f64> {
    list.concat()
}

#[test]
fn a_child_is_carried_by_its_parent() {
    let tree = Tree::new(
        &[0, 1, 2],
        &rows(&[at(1.0, 0.0, 0.0), at(0.0, 2.0, 0.0), at(0.0, 0.0, 3.0)]),
        &[],
    )
    .unwrap();
    let rest = tree.at_rest();
    assert_eq!(&rest[2][0..3], &[1.0, 2.0, 3.0]);
    // a frame moves the root: everything follows
    let posed = tree
        .pose(&rows(&[
            at(5.0, 0.0, 0.0),
            at(0.0, 2.0, 0.0),
            at(0.0, 0.0, 3.0),
        ]))
        .unwrap();
    assert_eq!(&posed[2][0..3], &[5.0, 2.0, 3.0]);
}

#[test]
fn a_turned_parent_turns_its_children_about_it() {
    // the root turned a quarter about z: the child at +x goes to +y
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let mut root = at(0.0, 0.0, 0.0);
    root[5] = s;
    root[6] = s;
    let tree = Tree::new(&[0, 1], &rows(&[root, at(1.0, 0.0, 0.0)]), &[]).unwrap();
    let child = tree.at_rest()[1];
    assert!(
        child[0].abs() < 1e-6 && (child[1] - 1.0).abs() < 1e-6,
        "{child:?}"
    );
}

#[test]
fn angles_count_only_the_nodes_with_joints() {
    // a hinge about z at the origin, a part on it with no joint
    let mut joints = vec![0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    joints.extend([0.0; JOINT_FLOATS]);
    let tree = Tree::new(
        &[0, 1],
        &rows(&[at(0.0, 0.0, 0.0), at(2.0, 0.0, 0.0)]),
        &joints,
    )
    .unwrap();
    assert_eq!(tree.joints(), 1);
    let part = tree.pose(&[90.0]).unwrap()[1];
    assert!(
        part[0].abs() < 1e-5 && (part[1] - 2.0).abs() < 1e-5,
        "{part:?}"
    );
    assert!(
        tree.pose(&[90.0, 0.0])
            .unwrap_err()
            .contains("an angle a joint (1)")
    );
}

#[test]
fn a_hidden_node_stays_hidden_and_keeps_its_color() {
    let mut hidden = at(0.0, 1.0, 0.0);
    hidden[3..7].copy_from_slice(&[0.0; 4]);
    hidden[10..13].copy_from_slice(&[0.2, 0.4, 0.6]);
    let tree = Tree::new(&[0, 1], &rows(&[at(0.0, 0.0, 0.0), hidden]), &[]).unwrap();
    let row = tree.at_rest()[1];
    assert_eq!(&row[3..7], &[0.0; 4]);
    assert_eq!(&row[10..13], &[0.2, 0.4, 0.6]);
    assert_eq!(&row[0..3], &[0.0, 1.0, 0.0]);
}

#[test]
fn bad_trees_are_errors_with_messages() {
    let one = rows(&[at(0.0, 0.0, 0.0)]);
    let two = rows(&[at(0.0, 0.0, 0.0), at(0.0, 0.0, 0.0)]);
    let err = |r: Result<Tree, String>| r.unwrap_err();
    assert!(err(Tree::new(&[], &[], &[])).contains("no nodes"));
    assert!(err(Tree::new(&[0, 2], &two, &[])).contains("an earlier node (1 to 1)"));
    assert!(err(Tree::new(&[1], &one, &[])).contains("an earlier node"));
    assert!(err(Tree::new(&[-1], &one, &[])).contains("parent -1"));
    assert!(err(Tree::new(&[0, 1], &one, &[])).contains("1 rest rows for 2 nodes"));
    assert!(err(Tree::new(&[0], &one, &[1.0, 2.0])).contains("2 Floats, where 1 nodes take 7"));
    let nan = [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, f64::NAN];
    assert!(err(Tree::new(&[0], &one, &nan)).contains("finite"));
}

#[test]
fn bad_poses_are_errors_with_messages() {
    let tree = Tree::new(&[0], &rows(&[at(0.0, 0.0, 0.0)]), &[]).unwrap();
    assert!(
        tree.pose(&[1.0, 2.0])
            .unwrap_err()
            .contains("a row a node (13)")
    );
    assert!(tree.angled(&[1.0]).unwrap_err().contains("no joints"));
    let hinge = Tree::new(
        &[0],
        &rows(&[at(0.0, 0.0, 0.0)]),
        &[0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
    )
    .unwrap();
    assert!(
        hinge
            .angled(&[f64::INFINITY])
            .unwrap_err()
            .contains("finite")
    );
}

#[test]
fn one_array_of_rows_splits_into_rest_rows_and_joints() {
    let row = at(1.0, 2.0, 3.0);
    let (rest, joints) = split_rows(1, &row).unwrap();
    assert_eq!((rest.as_slice(), joints.len()), (&row[..], 0));
    let hinge = [0.0, 1.0, 0.0, 4.0, 5.0, 6.0, 90.0];
    let both = [&row[..], &hinge, &row, &hinge].concat();
    let (rest, joints) = split_rows(2, &both).unwrap();
    assert_eq!(rest, [row, row].concat());
    assert_eq!(joints, [hinge, hinge].concat());
    assert_eq!(
        split_rows(2, &row).unwrap_err(),
        "tree rows: 13 Floats for 2 nodes: 13 a node (x y z, qx qy qz qw, sx sy sz, r g b) or 20 (then a joint: axis x y z, pivot x y z, rest angle)"
    );
    assert!(split_rows(0, &[]).is_err());
}

#[test]
fn nodes_are_found_by_name_the_first_in_tree_order() {
    let three = rows(&[at(0.0, 0.0, 0.0), at(1.0, 0.0, 0.0), at(2.0, 0.0, 0.0)]);
    let tree = Tree::new(&[0, 1, 2], &three, &[])
        .unwrap()
        .with_names(&["root", "head", "head"])
        .unwrap();
    assert_eq!(tree.node("head"), Some(1));
    assert_eq!(tree.node("root"), Some(0));
    assert_eq!(tree.node("tail"), None);
    assert_eq!(tree.node(""), None);
    let unnamed = Tree::new(&[0], &rows(&[at(0.0, 0.0, 0.0)]), &[]).unwrap();
    assert_eq!(unnamed.node(""), None);
    assert_eq!(
        Tree::new(&[0], &rows(&[at(0.0, 0.0, 0.0)]), &[])
            .unwrap()
            .with_names(&["a", "b"])
            .unwrap_err(),
        "tree: 2 names for 1 nodes (one a node)"
    );
}

#[test]
fn the_rest_rows_are_the_local_rows_given() {
    let two = rows(&[at(0.0, 1.0, 0.0), at(2.0, 0.0, 0.0)]);
    let tree = Tree::new(&[0, 1], &two, &[]).unwrap();
    assert_eq!(tree.rest_rows(), two);
    // posing by them draws the rest pose
    assert_eq!(tree.pose(&tree.rest_rows()).unwrap(), tree.at_rest());
}
