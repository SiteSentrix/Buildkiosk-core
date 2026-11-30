//! Project invitations: create, resend, cancel, list, and who may manage them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use buildkiosk_engine::EngineError;
use buildkiosk_testkit::{World, person};
use serde_json::json;

#[test]
fn invite_create_list_resend_revoke() {
    let mut w = World::new();
    let admin = w.admin();
    let p = w.project("Clinic");
    let id = w.ok(admin, "invite.create", json!({"project": p, "email": "Sub@Example.com", "role": "subcontractor", "expires": "2099-01-01"}))["id"]
        .clone();
    let rows = w.ok(admin, "invite.list", json!({"project": p}));
    assert_eq!(rows[0]["email"], "sub@example.com");
    assert_eq!(rows[0]["role"], "Subcontractor");
    assert_eq!(rows[0]["active"], true);
    // The same address can't be invited twice while its invitation is open.
    assert!(matches!(
        w.err(admin, "invite.create", json!({"project": p, "email": "sub@example.com", "role": "Architect"})),
        EngineError::Conflict(_)
    ));
    let r = w.ok(admin, "invite.resend", json!({"project": p, "id": id}));
    assert_eq!(r["generation"], 1);
    w.ok(admin, "invite.revoke", json!({"project": p, "id": id}));
    assert_eq!(w.ok(admin, "invite.list", json!({"project": p}))[0]["active"], false);
    assert!(matches!(w.err(admin, "invite.revoke", json!({"project": p, "id": id})), EngineError::Conflict(_)));
    assert!(matches!(w.err(admin, "invite.resend", json!({"project": p, "id": id})), EngineError::Conflict(_)));
    // After cancelling, the address can be invited again.
    w.ok(admin, "invite.create", json!({"project": p, "email": "sub@example.com", "role": "Consultant"}));
    w.assert_replay();
}

#[test]
fn invite_rejects_bad_input() {
    let mut w = World::new();
    let admin = w.admin();
    let p = w.project("Clinic");
    let e = w.err(admin, "invite.create", json!({"project": p, "email": "not-an-email", "role": "Owner"}));
    assert!(matches!(e, EngineError::BadParams { .. }), "{e}");
    let e = w.err(admin, "invite.create", json!({"project": p, "email": "a@b.co", "role": "Emperor"}));
    assert!(e.to_string().contains("role"), "{e}");
    let e = w.err(admin, "invite.create", json!({"project": p, "email": "a@b.co", "role": "Owner", "expires": "2001-01-01"}));
    assert!(e.to_string().contains("past"), "{e}");
    let e = w.err(admin, "invite.create", json!({"project": p, "email": "a@b.co", "role": "Owner", "template": 9999}));
    assert!(e.to_string().contains("template"), "{e}");
}

#[test]
fn invitations_stay_inside_their_project_and_need_project_admin() {
    let mut w = World::new();
    let admin = w.admin();
    let (a, b) = (w.project("Clinic"), w.project("Library"));
    let id = w.ok(admin, "invite.create", json!({"project": a, "email": "x@y.co", "role": "Architect"}))["id"].clone();
    // An id from another project answers "not found".
    assert!(matches!(w.err(admin, "invite.revoke", json!({"project": b, "id": id})), EngineError::NotFound(_)));
    assert!(w.ok(admin, "invite.list", json!({"project": b})).as_array().unwrap().is_empty());
    // A standard member of the project can't invite or list.
    let m = w.member(a, "Pat", "Lee", "Superintendent");
    assert!(matches!(w.err(person(m), "invite.create", json!({"project": a, "email": "q@y.co", "role": "Owner"})), EngineError::Forbidden(_)));
    assert!(matches!(w.err(person(m), "invite.list", json!({"project": a})), EngineError::Forbidden(_)));
}
