//! The operations of the policy locker (`AccountPut` 35, `OrgPolicy` 36, ADR 0086) take the
//! same status on a device that pinned the locker and on one that did not: the pin only
//! chooses which replica the core reads (§ 2.1), never how an operation is judged.

use std::sync::Arc;

use hirzla_access::approval::{ApprovalRequest, SensitiveAction};
use hirzla_access::org_policy::{OrgRules, Rules};
use hirzla_access::Role;
use hirzla_vault::model::OpId;

use super::support::*;
use crate::authz::AccessAuthorizer;
use crate::replica::OpStatus;

fn rules(auto_lock_max_s: u64) -> OrgRules {
    OrgRules {
        by_kind: [(
            2,
            Rules {
                auto_lock_max_s: Some(auto_lock_max_s),
                ..Rules::default()
            },
        )]
        .into(),
    }
}

#[test]
fn policy_locker_operations_take_the_same_status_pinned_or_not() {
    // Alice (owner, creator), Bob (owner), Carol (reader).
    let mut w = World::new(&[Role::Owner, Role::Reader]);
    let ids: Vec<_> = w.members.iter().map(|m| m.id()).collect();
    let locker = w.replicas[0].locker_id();

    // An owner sets Carol's kind: accepted. A reader sets her own: rejected. An unknown kind
    // is a valid operation (Q4).
    let mut ops: Vec<(OpId, bool)> = vec![
        (
            w.replicas[0].account_put(ids[2], 2, Some(1_000)).unwrap(),
            true,
        ),
        (w.replicas[2].account_put(ids[2], 1, None).unwrap(), false),
        (w.replicas[1].account_put(ids[1], 9, None).unwrap(), true),
    ];
    // A policy without the quorum: rejected; with Bob's approval on the same rules: accepted.
    ops.push((
        w.replicas[0]
            .org_policy([1; 16], vec![], rules(60))
            .unwrap(),
        false,
    ));
    let r = rules(120);
    let bob_ok = approve(
        &w.devices[1],
        &ApprovalRequest {
            locker_id: locker,
            request_id: [2; 16],
            action: SensitiveAction::OrgPolicy,
            target: None,
            detail: None,
            issuer: ids[0],
            approver_member: ids[1],
            approver_device: w.devices[1].device_id(),
            rules_hash: Some(r.hash().unwrap()),
        },
    )
    .unwrap();
    ops.push((
        w.replicas[0].org_policy([2; 16], vec![bob_ok], r).unwrap(),
        true,
    ));
    w.sync();
    w.assert_converged();

    let all = w.replicas[0].all_ops();
    let fresh = |genesis| {
        let mut r = R::join(Arc::clone(&w.devices[2]), AccessAuthorizer, locker, genesis);
        r.set_clock(fixed_clock);
        r.ingest(all.clone()).unwrap();
        r
    };
    let pinned = fresh(w.replicas[0].genesis());
    let unpinned = fresh(None);
    assert_eq!(pinned.fingerprint(), unpinned.fingerprint());
    for (op, accepted) in ops {
        let s = pinned.status(&op);
        assert_eq!(s, unpinned.status(&op));
        assert_eq!(s, w.replicas[2].status(&op));
        if accepted {
            assert_eq!(s, Some(OpStatus::Applied));
        } else {
            assert!(matches!(s, Some(OpStatus::Rejected(_))), "{s:?}");
        }
    }
}
