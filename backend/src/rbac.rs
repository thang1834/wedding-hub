//! RBAC: `resource:action` permissions plus data-scope checks (feature #6).
//! Role → permission mapping mirrors docs/04-security-privacy/
//! rbac-permission-matrix.md for the GĐ0 surface; the same rows are seeded
//! into `roles` / `permissions` / `role_permissions` by migration 0002.

use crate::error::{ApiError, ApiResult};
use uuid::Uuid;

pub const ROLE_PLATFORM_ADMIN: &str = "PLATFORM_ADMIN";
pub const ROLE_PLATFORM_SUPPORT: &str = "PLATFORM_SUPPORT";
pub const ROLE_VENDOR_OWNER: &str = "VENDOR_OWNER";
pub const ROLE_VENDOR_MANAGER: &str = "VENDOR_MANAGER";
pub const ROLE_VENDOR_STAFF: &str = "VENDOR_STAFF";
pub const ROLE_FREELANCER: &str = "FREELANCER";
pub const ROLE_COUPLE_OWNER: &str = "COUPLE_OWNER";
pub const ROLE_FAMILY_MEMBER: &str = "FAMILY_MEMBER";
pub const ROLE_GUEST: &str = "GUEST";
pub const ROLE_PARTNER: &str = "PARTNER";

pub const ALL_ROLES: &[&str] = &[
    ROLE_PLATFORM_ADMIN,
    ROLE_PLATFORM_SUPPORT,
    ROLE_VENDOR_OWNER,
    ROLE_VENDOR_MANAGER,
    ROLE_VENDOR_STAFF,
    ROLE_FREELANCER,
    ROLE_COUPLE_OWNER,
    ROLE_FAMILY_MEMBER,
    ROLE_GUEST,
    ROLE_PARTNER,
];

/// Permissions granted to a role within its own scope. Scope (which
/// organization / wedding project / self) is checked separately — having a
/// permission never grants access to another tenant's data.
pub fn role_permissions(role: &str) -> &'static [&'static str] {
    match role {
        ROLE_PLATFORM_ADMIN => &[
            "taxonomy:manage",
            "platform_config:manage",
            "audit_log:read",
            "organization:read",
            "media:read",
        ],
        ROLE_PLATFORM_SUPPORT => &["audit_log:read"],
        ROLE_VENDOR_OWNER => &[
            "organization:create",
            "organization:read",
            "organization:update",
            "branch:manage",
            "branch:read",
            "membership:invite",
            "membership:revoke",
            "membership:read",
            "media:upload",
            "media:read",
            "audit_log:read",
            "notification:read",
        ],
        ROLE_VENDOR_MANAGER => &[
            "organization:read",
            "branch:read",
            "membership:invite",
            "membership:read",
            "media:upload",
            "media:read",
            "audit_log:read",
            "notification:read",
        ],
        ROLE_VENDOR_STAFF | ROLE_FREELANCER => &[
            "organization:read",
            "branch:read",
            "media:upload",
            "media:read",
            "notification:read",
        ],
        ROLE_COUPLE_OWNER | ROLE_FAMILY_MEMBER | ROLE_PARTNER => {
            &["media:upload", "media:read", "notification:read"]
        }
        _ => &[],
    }
}

pub fn has_permission(role: &str, permission: &str) -> bool {
    role_permissions(role).contains(&permission)
}

/// Data scope a permission is exercised in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Platform,
    Organization(Uuid),
    SelfUser(Uuid),
}

/// An authenticated principal with the roles it holds per scope.
#[derive(Debug, Clone)]
pub struct Principal {
    pub user_id: Uuid,
    pub platform_role: Option<String>,
    /// (`organization_id`, role) for every active membership.
    pub memberships: Vec<(Uuid, String)>,
}

impl Principal {
    pub fn role_in_org(&self, organization_id: Uuid) -> Option<&str> {
        self.memberships
            .iter()
            .find(|(org, _)| *org == organization_id)
            .map(|(_, role)| role.as_str())
    }

    /// Permission + scope check. Cross-tenant access fails even when the
    /// principal holds the same permission in another organization.
    pub fn require(&self, permission: &str, scope: Scope) -> ApiResult<()> {
        let allowed = match scope {
            Scope::Platform => self
                .platform_role
                .as_deref()
                .is_some_and(|role| has_permission(role, permission)),
            Scope::Organization(org_id) => {
                self.role_in_org(org_id)
                    .is_some_and(|role| has_permission(role, permission))
                    || self
                        .platform_role
                        .as_deref()
                        .is_some_and(|role| has_permission(role, permission))
            }
            Scope::SelfUser(user_id) => user_id == self.user_id,
        };
        if allowed {
            Ok(())
        } else if matches!(scope, Scope::Organization(org) if self.role_in_org(org).is_none())
            && self.platform_role.is_none()
        {
            Err(ApiError::not_a_member())
        } else {
            Err(ApiError::forbidden())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn principal(org: Uuid, role: &str) -> Principal {
        Principal {
            user_id: Uuid::new_v4(),
            platform_role: None,
            memberships: vec![(org, role.to_owned())],
        }
    }

    #[test]
    fn owner_can_manage_own_org_but_not_another_tenant() {
        let org_a = Uuid::new_v4();
        let org_b = Uuid::new_v4();
        let owner = principal(org_a, ROLE_VENDOR_OWNER);
        assert!(owner
            .require("branch:manage", Scope::Organization(org_a))
            .is_ok());
        let err = owner
            .require("branch:manage", Scope::Organization(org_b))
            .expect_err("cross-tenant must be denied");
        assert_eq!(err.code, "NOT_A_MEMBER");
    }

    #[test]
    fn staff_lacks_management_permissions_in_own_org() {
        let org = Uuid::new_v4();
        let staff = principal(org, ROLE_VENDOR_STAFF);
        assert!(staff
            .require("organization:read", Scope::Organization(org))
            .is_ok());
        let err = staff
            .require("membership:invite", Scope::Organization(org))
            .expect_err("staff cannot invite");
        assert_eq!(err.code, "FORBIDDEN");
    }

    #[test]
    fn self_scope_only_for_own_user() {
        let me = principal(Uuid::new_v4(), ROLE_COUPLE_OWNER);
        assert!(me
            .require("notification:read", Scope::SelfUser(me.user_id))
            .is_ok());
        assert!(me
            .require("notification:read", Scope::SelfUser(Uuid::new_v4()))
            .is_err());
    }
}
