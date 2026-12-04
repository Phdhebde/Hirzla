//! Authorisation of `AccountPut` (35) and `OrgPolicy` (36) (ADR 0086, `sync-protocol.md`
//! § 7.3): an `Owner` emits them, the quorum and approvals of `Policy` apply to `OrgPolicy`
//! with approvals bound to the rules, they are refused in a personal locker, and the derived
//! state keeps the greatest of each in total order.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use common::*;
use hirzla_access::approval::{ApprovalRequest, SensitiveAction};
use hirzla_access::authz::ControlStatus;
use hirzla_access::control::{AccountPut, Approval, ControlBody, OrgPolicy};
use hirzla_access::org_policy::{OrgRules, Rules};
use hirzla_access::{Denial, Role};
use hirzla_vault::model::Id16;

struct Org {
    alice: Person,
    bob: Person,
    carol: Person,
    sim: Sim,
}

/// Alice creates the policy locker; Bob `Owner`; Carol `Reader`.
fn org() -> Org {
    let alice = Person::new(1, 1);
    let bob = Person::new(2, 1);
    let carol = Person::new(3, 1);
    let mut sim = Sim::create(&alice, false);
    sim.grant(alice.dev(), &bob, Role::Owner);
    sim.grant(alice.dev(), &carol, Role::Reader);
    Org {
        alice,
        bob,
        carol,
        sim,
    }
}

fn put(member: Id16, kind: u64, not_after_ms: Option<u64>) -> ControlBody {
    ControlBody::AccountPut(AccountPut {
        member,
        account_kind: kind,
        not_after_ms,
    })
}

fn rules(auto_lock: u64) -> OrgRules {
    let mut r = OrgRules::default();
    r.by_kind.insert(
        2,
        Rules {
            auto_lock_max_s: Some(auto_lock),
            ..Rules::default()
        },
    );
    r
}

fn org_approvals(
    request_id: Id16,
    issuer: Id16,
    signed: &OrgRules,
    action: SensitiveAction,
    approvers: &[&Dev],
) -> Vec<Approval> {
    let hash = signed.hash().unwrap();
    approvers
        .iter()
        .map(|d| {
            ApprovalRequest {
                locker_id: Sim::locker_id(),
                request_id,
                action,
                target: None,
                detail: None,
                issuer,
                approver_member: d.member,
                approver_device: d.device,
                rules_hash: Some(hash),
            }
            .approve(&d.sign)
            .unwrap()
        })
        .collect()
}

fn policy(request_id: Id16, approvals: Vec<Approval>, rules: OrgRules) -> ControlBody {
    ControlBody::OrgPolicy(OrgPolicy {
        request_id,
        approvals,
        rules,
    })
}

#[test]
fn account_put_needs_an_owner_and_the_greatest_wins() {
    let mut o = org();
    let carol = o.carol.id();
    let p1 = o.sim.emit(o.alice.dev(), |_, _| put(carol, 2, Some(1_000)));
    let p2 = o.sim.emit(o.bob.dev(), |_, _| put(carol, 1, None));
    // A reader may not set a kind, not even its own.
    let p3 = o.sim.emit(o.carol.dev(), |_, _| put(carol, 1, None));
    assert_eq!(o.sim.status(&p1), ControlStatus::Accepted);
    assert_eq!(o.sim.status(&p2), ControlStatus::Accepted);
    assert_eq!(
        o.sim.status(&p3),
        ControlStatus::Rejected(Denial::RoleTooLow)
    );
    let state = o.sim.compute();
    let entry = state.state().accounts().get(&carol).unwrap();
    assert_eq!(entry.account_kind, 1);
    assert_eq!(entry.not_after_ms, None);
    assert_eq!(entry.op_id, p2);
}

#[test]
fn account_put_target_need_not_be_a_member_and_unknown_kinds_are_accepted() {
    let mut o = org();
    let stranger = member_id(9);
    let p = o.sim.emit(o.alice.dev(), |_, _| put(stranger, 7, Some(5)));
    assert_eq!(o.sim.status(&p), ControlStatus::Accepted);
    let state = o.sim.compute();
    assert_eq!(
        state
            .state()
            .accounts()
            .get(&stranger)
            .unwrap()
            .account_kind,
        7
    );
}

#[test]
fn both_kinds_are_refused_in_a_personal_locker() {
    let alice = Person::new(1, 1);
    let mut sim = Sim::create(&alice, true);
    let me = alice.id();
    let p = sim.emit(alice.dev(), |_, _| put(me, 1, None));
    assert_eq!(
        sim.status(&p),
        ControlStatus::Rejected(Denial::PersonalLocker)
    );
    let q = sim.emit(alice.dev(), |_, _| policy([1; 16], vec![], rules(60)));
    assert_eq!(
        sim.status(&q),
        ControlStatus::Rejected(Denial::PersonalLocker)
    );
}

#[test]
fn org_policy_takes_the_quorum_and_rules_bound_approvals() {
    // Alone, an owner does not meet the default quorum of 2.
    let mut o = org();
    let p = o
        .sim
        .emit(o.alice.dev(), |_, _| policy([1; 16], vec![], rules(60)));
    assert_eq!(
        o.sim.status(&p),
        ControlStatus::Rejected(Denial::QuorumNotMet)
    );

    // With Bob's approval on the same rules: accepted.
    let mut o = org();
    let r = rules(60);
    let a = org_approvals(
        [2; 16],
        o.alice.id(),
        &r,
        SensitiveAction::OrgPolicy,
        &[o.bob.dev()],
    );
    let p = o.sim.emit(o.alice.dev(), {
        let r = r.clone();
        move |_, _| policy([2; 16], a, r)
    });
    assert_eq!(o.sim.status(&p), ControlStatus::Accepted);
    let state = o.sim.compute();
    let entry = state.state().org_policy().unwrap();
    assert_eq!(entry.rules, r);
    assert_eq!(entry.op_id, p);

    // Approvals for other rules: the rules do not give back `rules_hash`, rejected.
    let mut o = org();
    let a = org_approvals(
        [3; 16],
        o.alice.id(),
        &rules(60),
        SensitiveAction::OrgPolicy,
        &[o.bob.dev()],
    );
    let p = o
        .sim
        .emit(o.alice.dev(), |_, _| policy([3; 16], a, rules(30)));
    assert_eq!(
        o.sim.status(&p),
        ControlStatus::Rejected(Denial::InvalidApproval)
    );

    // Approvals signed as another action (quorum change, export): rejected.
    for action in [SensitiveAction::Policy, SensitiveAction::LockerExport] {
        let mut o = org();
        let r = rules(60);
        let a = org_approvals([4; 16], o.alice.id(), &r, action, &[o.bob.dev()]);
        let p = o.sim.emit(o.alice.dev(), move |_, _| policy([4; 16], a, r));
        assert_eq!(
            o.sim.status(&p),
            ControlStatus::Rejected(Denial::InvalidApproval)
        );
    }

    // A reader's approval does not count.
    let mut o = org();
    let r = rules(60);
    let a = org_approvals(
        [5; 16],
        o.alice.id(),
        &r,
        SensitiveAction::OrgPolicy,
        &[o.carol.dev()],
    );
    let p = o.sim.emit(o.alice.dev(), move |_, _| policy([5; 16], a, r));
    assert_eq!(
        o.sim.status(&p),
        ControlStatus::Rejected(Denial::InvalidApproval)
    );

    // A reader may not emit one, even with the owners' approvals.
    let mut o = org();
    let r = rules(60);
    let a = org_approvals(
        [6; 16],
        o.carol.id(),
        &r,
        SensitiveAction::OrgPolicy,
        &[o.alice.dev(), o.bob.dev()],
    );
    let p = o.sim.emit(o.carol.dev(), move |_, _| policy([6; 16], a, r));
    assert_eq!(
        o.sim.status(&p),
        ControlStatus::Rejected(Denial::RoleTooLow)
    );
}

#[test]
fn the_greatest_org_policy_replaces_the_previous_one_and_request_ids_serve_once() {
    let mut o = org();
    let (r1, r2) = (rules(60), rules(120));
    let a1 = org_approvals(
        [1; 16],
        o.alice.id(),
        &r1,
        SensitiveAction::OrgPolicy,
        &[o.bob.dev()],
    );
    let p1 = o.sim.emit(o.alice.dev(), {
        let r1 = r1.clone();
        move |_, _| policy([1; 16], a1, r1)
    });
    let a2 = org_approvals(
        [2; 16],
        o.bob.id(),
        &r2,
        SensitiveAction::OrgPolicy,
        &[o.alice.dev()],
    );
    let p2 = o.sim.emit(o.bob.dev(), {
        let r2 = r2.clone();
        move |_, _| policy([2; 16], a2, r2)
    });
    let a3 = org_approvals(
        [1; 16],
        o.alice.id(),
        &r1,
        SensitiveAction::OrgPolicy,
        &[o.bob.dev()],
    );
    let p3 = o
        .sim
        .emit(o.alice.dev(), move |_, _| policy([1; 16], a3, r1));
    assert_eq!(o.sim.status(&p1), ControlStatus::Accepted);
    assert_eq!(o.sim.status(&p2), ControlStatus::Accepted);
    assert_eq!(
        o.sim.status(&p3),
        ControlStatus::Rejected(Denial::RequestId)
    );
    assert_eq!(o.sim.compute().state().org_policy().unwrap().rules, r2);
}

#[test]
fn an_unreadable_policy_is_still_a_valid_operation() {
    let mut o = org();
    let mut r = OrgRules::default();
    r.by_kind.insert(
        9,
        Rules {
            unknown: vec![(42, hirzla_vault::cbor::Value::Bool(true))],
            ..Rules::default()
        },
    );
    assert!(!r.is_readable());
    let a = org_approvals(
        [1; 16],
        o.alice.id(),
        &r,
        SensitiveAction::OrgPolicy,
        &[o.bob.dev()],
    );
    let p = o.sim.emit(o.alice.dev(), move |_, _| policy([1; 16], a, r));
    assert_eq!(o.sim.status(&p), ControlStatus::Accepted);
}
