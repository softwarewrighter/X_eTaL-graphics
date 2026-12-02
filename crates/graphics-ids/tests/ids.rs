//! Ids as X_eTaL sees them: positive Ints naming a resource's kind,
//! slot and generation; every misuse is an error with a message.

use graphics_ids::{IdError, Kind, Registry};

#[test]
fn an_id_names_its_resource_until_released() {
    let mut meshes = Registry::new(Kind::Mesh);
    let a = meshes.insert("triangle").unwrap();
    let b = meshes.insert("cube").unwrap();
    assert!(a > 0 && b > 0 && a != b, "ids are positive Ints");
    assert_eq!(meshes.get(a), Ok(&"triangle"));
    assert_eq!(meshes.get(b), Ok(&"cube"));
    assert_eq!(meshes.release(a), Ok("triangle"));
    assert_eq!(meshes.get(a), Err(IdError::Released(a)));
    assert_eq!(meshes.release(a), Err(IdError::Released(a)));
    assert_eq!(meshes.len(), 1);
}

#[test]
fn a_reused_slot_gets_a_new_id_and_the_old_one_stays_stale() {
    let mut meshes = Registry::new(Kind::Mesh);
    let old = meshes.insert(1).unwrap();
    meshes.release(old).unwrap();
    let new = meshes.insert(2).unwrap();
    assert_ne!(old, new);
    assert_eq!(meshes.get(new), Ok(&2));
    assert_eq!(meshes.get(old), Err(IdError::Released(old)));
}

#[test]
fn ids_of_another_kind_and_made_up_ids_are_refused() {
    let mut meshes = Registry::new(Kind::Mesh);
    let mut cameras = Registry::new(Kind::Camera);
    let mesh = meshes.insert(()).unwrap();
    let camera = cameras.insert(()).unwrap();
    assert_eq!(
        meshes.get(camera),
        Err(IdError::WrongKind {
            id: camera,
            is: Kind::Camera,
            want: Kind::Mesh
        })
    );
    assert_eq!(meshes.get(0), Err(IdError::NotAnId(0)));
    assert_eq!(meshes.get(-5), Err(IdError::NotAnId(-5)));
    assert_eq!(meshes.get(mesh + 1000), Err(IdError::Unknown(mesh + 1000)));
}

#[test]
fn errors_say_what_went_wrong_in_words() {
    let mut meshes = Registry::new(Kind::Mesh);
    let mut cameras = Registry::new(Kind::Camera);
    let camera = cameras.insert(()).unwrap();
    let mesh = meshes.insert(()).unwrap();
    meshes.release(mesh).unwrap();
    let text = |e: IdError| e.to_string();
    assert_eq!(
        text(meshes.get(mesh).unwrap_err()),
        format!("mesh id {mesh} was released")
    );
    assert_eq!(
        text(meshes.get(camera).unwrap_err()),
        format!("id {camera} is a camera, not a mesh")
    );
    assert_eq!(text(meshes.get(7).unwrap_err()), "7 is not a graphics id");
}

#[test]
fn every_kind_has_a_name_and_its_ids_say_so() {
    for kind in Kind::ALL {
        let mut r = Registry::new(kind);
        let id = r.insert(()).unwrap();
        assert_eq!(Kind::of(id), Some(kind));
        assert!(!kind.name().is_empty());
    }
}

#[test]
fn a_full_registry_is_an_error_not_a_crash() {
    assert_eq!(
        IdError::Full(Kind::Mesh).to_string(),
        format!(
            "too many mesh resources (at most {})",
            graphics_ids::MAX_SLOTS
        )
    );
}

#[test]
fn a_resource_changes_in_place_under_the_same_id() {
    let mut meshes = Registry::new(Kind::Mesh);
    let id = meshes.insert(1).unwrap();
    *meshes.get_mut(id).unwrap() = 2;
    assert_eq!(meshes.get(id), Ok(&2));
    meshes.release(id).unwrap();
    assert_eq!(meshes.get_mut(id), Err(IdError::Released(id)));
}
