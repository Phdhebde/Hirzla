//! Every enumeration made by `wire_enum!`: its numbers and names round-trip, and are unique.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;

macro_rules! round_trip {
    ($($t:ty),+ $(,)?) => {
        $({
            let mut numbers = BTreeSet::new();
            let mut names = BTreeSet::new();
            for v in <$t>::ALL {
                assert_eq!(<$t>::from_u64(v as u64), Some(v));
                assert!(numbers.insert(v as u64), "{v:?}");
                assert!(names.insert(v.name()), "{v:?}");
                assert!(!v.name().is_empty());
            }
            for n in 0..=300 {
                assert_eq!(<$t>::from_u64(n).is_some(), numbers.contains(&n), "{n}");
            }
        })+
    };
}

#[test]
fn wire_enums_round_trip() {
    round_trip!(
        crate::proto::ErrorCode,
        crate::proto::Op,
        crate::agent::proto::AgentOp,
        crate::connections::proto::ConnectionOp,
        crate::folders::proto::FolderOp,
        crate::locker_export::proto::ExportOp,
        crate::methods::proto::MethodOp,
        crate::org::proto::OrgOp,
        crate::passkey::proto::PasskeyOp,
        crate::profiles::proto::ProfileOp,
        crate::selfmode::proto::SelfOp,
        crate::server_mode::proto::ServerOp,
        crate::ssh::proto::SshOp,
        crate::totp::proto::TotpOp,
        crate::transfer::proto::TransferOp,
    );
}
