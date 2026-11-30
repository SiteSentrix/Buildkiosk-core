//! Invitations for outside people to join one project with a role (part 1: the records and who can manage them).
//!
//! A project admin invites a subcontractor, architect, owner or consultant by email; the invitation names the
//! project, the role and, optionally, the permission template the person will get. The emailed link is worked out by the
//! server from its secret and is never stored, so nothing here (or in the journal) can open it. Accepting an invitation
//! and sending the email come in later parts and run as system commands; nothing here gives anyone access.

use buildkiosk_core::Id;
use buildkiosk_model::perm::{PermissionTemplate, ProjectInvitation};
use buildkiosk_model::project::Project;
use buildkiosk_model::{Level, Tool};
use serde_json::{Value, json};

use super::{Access, CommandSpec};
use crate::ctx::{Read, in_project};
use crate::view::json;
use crate::{Ctx, EngineError, Params, Result, View};

/// Roles an outside person can be invited with.
pub const ROLES: &[&str] = &["Subcontractor", "Architect", "Owner", "Consultant"];
/// Most invitations (open or not) one project keeps.
const MAX_INVITATIONS: usize = 500;

pub const COMMANDS: &[CommandSpec] = &[
    CommandSpec::mutate(
        "invite.create",
        "Invite an outside person to a project",
        Tool::ProjectDirectory,
        Access::Project(Level::Admin),
        "project: project id; email: the person's address; role: Subcontractor|Architect|Owner|Consultant; template?: permission template id; expires?: YYYY-MM-DD (the link stops working after that day; blank means until cancelled)",
        create,
    ),
    CommandSpec::mutate(
        "invite.resend",
        "Send a project invitation again",
        Tool::ProjectDirectory,
        Access::Project(Level::Admin),
        "project: project id; id: invitation id; expires?: YYYY-MM-DD (a new link; the earlier one stops working)",
        resend,
    ),
    CommandSpec::mutate(
        "invite.revoke",
        "Cancel a project invitation",
        Tool::ProjectDirectory,
        Access::Project(Level::Admin),
        "project: project id; id: invitation id",
        revoke,
    ),
    CommandSpec::query(
        "invite.list",
        "List a project's invitations",
        Tool::ProjectDirectory,
        Access::Project(Level::Admin),
        "project: project id (who was invited, with what role, when, and whether the link still works; never the link itself)",
        list,
    ),
];

fn live_invitation<'t>(ctx: &'t Ctx<'_>, project: Id<Project>, id: Id<ProjectInvitation>) -> Result<&'t ProjectInvitation> {
    in_project(&ctx.state.invitations, project, id, "invitation")
}

fn create(ctx: &mut Ctx<'_>, p: &Params<'_>) -> Result<Value> {
    let project: Id<Project> = p.id("project")?;
    let email = p.email("email")?.ok_or_else(|| p.bad("email", "is required"))?;
    let role = p.req_text("role", 40)?;
    let role = ROLES
        .iter()
        .find(|r| r.eq_ignore_ascii_case(&role))
        .ok_or_else(|| p.bad("role", format!("must be one of {}", ROLES.join(", "))))?
        .to_string();
    let template: Option<Id<PermissionTemplate>> = p.opt_id("template")?;
    if let Some(t) = template
        && ctx.state.templates.get(t).is_none_or(|t| t.deleted.is_some())
    {
        return Err(p.bad("template", "is not a permission template of this company"));
    }
    let expires = p.date("expires")?;
    if expires.is_some_and(|d| d < ctx.today()) {
        return Err(p.bad("expires", "is in the past"));
    }
    let mine = || ctx.state.invitations.iter().filter(|i| i.project == project);
    if mine().any(|i| i.email == email && i.revoked.is_none()) {
        return Err(EngineError::conflict("that address already has an invitation to this project; send it again instead"));
    }
    if mine().count() >= MAX_INVITATIONS {
        return Err(EngineError::conflict(format!("a project can have at most {MAX_INVITATIONS} invitations")));
    }
    let id = ctx.state.invitations.alloc();
    let created = ctx.stamp();
    ctx.state.invitations.put(ProjectInvitation { id, project, email, role, template, generation: 0, expires, created, sent: None, revoked: None });
    Ok(json!({ "id": id }))
}

fn resend(ctx: &mut Ctx<'_>, p: &Params<'_>) -> Result<Value> {
    let project: Id<Project> = p.id("project")?;
    let mut inv = live_invitation(ctx, project, p.id("id")?)?.clone();
    if inv.revoked.is_some() {
        return Err(EngineError::conflict("that invitation was cancelled; invite the person again"));
    }
    if p.present("expires") {
        let expires = p.date("expires")?;
        if expires.is_some_and(|d| d < ctx.today()) {
            return Err(p.bad("expires", "is in the past"));
        }
        inv.expires = expires;
    }
    inv.generation = inv.generation.checked_add(1).ok_or_else(|| EngineError::conflict("that invitation was sent too many times"))?;
    inv.sent = None;
    let (id, generation) = (inv.id, inv.generation);
    ctx.state.invitations.put(inv);
    Ok(json!({ "id": id, "generation": generation }))
}

fn revoke(ctx: &mut Ctx<'_>, p: &Params<'_>) -> Result<Value> {
    let project: Id<Project> = p.id("project")?;
    let mut inv = live_invitation(ctx, project, p.id("id")?)?.clone();
    if inv.revoked.is_some() {
        return Err(EngineError::conflict("that invitation is already cancelled"));
    }
    inv.revoked = Some(ctx.stamp());
    let id = inv.id;
    ctx.state.invitations.put(inv);
    Ok(json!({ "id": id }))
}

fn list(v: &View<'_>, p: &Params<'_>) -> Result<Value> {
    let project: Id<Project> = p.id("project")?;
    let today = v.today();
    let rows: Vec<Value> = v
        .state
        .invitations
        .iter()
        .filter(|i| i.project == project)
        .map(|i| {
            json!({ "id": i.id, "email": i.email, "role": i.role, "template": i.template, "expires": i.expires, "created": i.created,
                "sent": i.sent, "revoked": i.revoked, "active": i.active(today) })
        })
        .collect();
    json(&rows)
}
