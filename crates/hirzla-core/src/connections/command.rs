//! The command line that opens a connection with the system's OpenSSH clients. It is shown or
//! copied, or its arguments handed to the client by the desktop application (ADR 0109). It holds no
//! secret: neither the password nor the key.

use hirzla_vault::secret::SecretType;

use super::proto::{ConnectionCard, LinkState, ResolvedLink};

/// The OpenSSH client a command is for. Both take the same port and jump hosts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// A shell on the machine: `ssh`.
    Ssh,
    /// Its files: `sftp`.
    Sftp,
}

impl Tool {
    /// Name of the program.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Tool::Ssh => "ssh",
            Tool::Sftp => "sftp",
        }
    }
}

/// Whether `s` can be shown in a command without quoting.
fn shell_safe(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':'))
}

/// `[user@]host[:port]` of a jump host, as `ssh -J` reads it.
fn jump_spec(j: &ResolvedLink) -> Option<String> {
    let host = j.host.as_ref()?;
    if !shell_safe(host) {
        return None;
    }
    let mut out = String::new();
    if let Some(u) = &j.username {
        if !shell_safe(u) || u.contains(':') {
            return None;
        }
        out.push_str(u);
        out.push('@');
    }
    // An IPv6 address takes brackets before a port.
    if host.contains(':') {
        out.push('[');
        out.push_str(host);
        out.push(']');
    } else {
        out.push_str(host);
    }
    match j.port {
        Some(22) | None => {}
        Some(p) => out.push_str(&format!(":{p}")),
    }
    Some(out)
}

/// The command of an SSH connection whose every jump host is valid; `None` for an RDP
/// connection, a broken chain, or a value that would need quoting.
#[must_use]
pub fn command(card: &ConnectionCard, tool: Tool) -> Option<String> {
    let arguments = arguments(card, tool)?;
    Some(format!("{} {}", tool.name(), arguments.join(" ")))
}

/// The arguments of that command, one by one, under the same conditions.
#[must_use]
pub fn arguments(card: &ConnectionCard, tool: Tool) -> Option<Vec<String>> {
    if card.secret_type != SecretType::SshConnection {
        return None;
    }
    let host = card.fields.host.as_ref()?;
    if !shell_safe(host) || card.jumps.iter().any(|j| j.state != LinkState::Valid) {
        return None;
    }
    let mut out = Vec::new();
    if card.effective_port != 22 {
        let port = match tool {
            Tool::Ssh => "-p",
            Tool::Sftp => "-P",
        };
        out.push(port.to_owned());
        out.push(card.effective_port.to_string());
    }
    if !card.jumps.is_empty() {
        // The card lists the nearest jump host first; `-J` wants the first hop first.
        let specs = card
            .jumps
            .iter()
            .rev()
            .map(jump_spec)
            .collect::<Option<Vec<String>>>()?;
        out.push("-J".to_owned());
        out.push(specs.join(","));
    }
    let mut target = String::new();
    if let Some(u) = &card.fields.username {
        if !shell_safe(u) || u.contains(':') {
            return None;
        }
        target.push_str(u);
        target.push('@');
    }
    // `sftp` reads what follows a colon as a path: an IPv6 address takes brackets there.
    if tool == Tool::Sftp && host.contains(':') {
        target.push_str(&format!("[{}]", host.as_str()));
    } else {
        target.push_str(host);
    }
    out.push(target);
    Some(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use hirzla_vault::secret::SecretLink;
    use zeroize::Zeroizing;

    use super::super::proto::ConnectionFields;
    use super::*;

    fn ssh_command(card: &ConnectionCard) -> Option<String> {
        command(card, Tool::Ssh)
    }

    fn z(s: &str) -> Zeroizing<String> {
        Zeroizing::new(s.to_owned())
    }

    fn link(n: u8) -> SecretLink {
        SecretLink {
            locker: [n; 16],
            secret: [n; 16],
        }
    }

    fn jump(title: &str, host: &str, port: u16, user: Option<&str>) -> ResolvedLink {
        ResolvedLink {
            link: link(1),
            state: LinkState::Valid,
            title: Some(z(title)),
            host: Some(z(host)),
            port: Some(port),
            username: user.map(z),
            public_key: None,
        }
    }

    fn card(host: &str, port: Option<u16>, user: Option<&str>) -> ConnectionCard {
        ConnectionCard {
            secret_type: SecretType::SshConnection,
            trashed: false,
            fields: ConnectionFields {
                title: Some(z("Serveur web")),
                host: Some(z(host)),
                port,
                username: user.map(z),
                ..ConnectionFields::default()
            },
            has_password: true,
            has_notes: false,
            tags: Vec::new(),
            effective_port: port.unwrap_or(22),
            ssh_key: None,
            jumps: Vec::new(),
        }
    }

    #[test]
    fn the_ssh_command_follows_the_jump_chain() {
        assert_eq!(
            ssh_command(&card("web-01.exemple.test", None, Some("admin"))).unwrap(),
            "ssh admin@web-01.exemple.test"
        );
        assert_eq!(
            ssh_command(&card("web-01", Some(2200), None)).unwrap(),
            "ssh -p 2200 web-01"
        );
        // Nearest jump host first in the card, first hop first for `ssh -J`.
        let mut c = card("web-01", None, Some("admin"));
        c.jumps = vec![
            jump("Bastion interne", "10.0.0.1", 22, None),
            jump("Bastion Hornn", "2001:db8::1", 2222, Some("max")),
        ];
        assert_eq!(
            ssh_command(&c).unwrap(),
            "ssh -J max@[2001:db8::1]:2222,10.0.0.1 admin@web-01"
        );
    }

    #[test]
    fn the_arguments_are_those_of_the_command() {
        let mut c = card("web-01", Some(2200), Some("admin"));
        c.jumps = vec![jump("Bastion", "10.0.0.1", 22, None)];
        assert_eq!(
            arguments(&c, Tool::Ssh).unwrap(),
            ["-p", "2200", "-J", "10.0.0.1", "admin@web-01"]
        );
        // A value to quote gives no argument at all, not a cleaned one.
        assert!(arguments(&card("web-01", None, Some("a b")), Tool::Ssh).is_none());
        assert!(arguments(&card("-oProxyCommand", None, None), Tool::Ssh).is_none());
    }

    #[test]
    fn no_ssh_command_for_rdp_a_broken_chain_or_a_value_to_quote() {
        let mut rdp = card("poste", None, None);
        rdp.secret_type = SecretType::RdpConnection;
        assert!(ssh_command(&rdp).is_none());

        let mut broken = card("web-01", None, None);
        broken.jumps = vec![ResolvedLink::bare(link(2), LinkState::Broken)];
        assert!(ssh_command(&broken).is_none());
        broken.jumps = vec![jump("Bastion", "b", 22, None)];
        broken.jumps[0].state = LinkState::Trashed;
        assert!(ssh_command(&broken).is_none());

        // A user name with a space or a shell character is never pasted into a command.
        assert!(ssh_command(&card("web-01", None, Some("Max Dupont"))).is_none());
        assert!(ssh_command(&card("web-01", None, Some("a;b"))).is_none());
        let mut c = card("web-01", None, None);
        c.jumps = vec![jump("Bastion", "b", 22, Some("$(x)"))];
        assert!(ssh_command(&c).is_none());
    }

    #[test]
    fn the_sftp_command_has_its_own_port_option_and_brackets() {
        let mut c = card("2001:db8::7", Some(2200), Some("depot"));
        c.jumps = vec![jump("Bastion", "b.exemple.test", 2222, None)];
        assert_eq!(
            command(&c, Tool::Sftp).unwrap(),
            "sftp -P 2200 -J b.exemple.test:2222 depot@[2001:db8::7]"
        );
        assert_eq!(
            command(&card("web-01", None, None), Tool::Sftp).unwrap(),
            "sftp web-01"
        );
        assert!(command(&card("-oProxyCommand", None, None), Tool::Sftp).is_none());
        assert!(command(&card("web-01", None, Some("a;b")), Tool::Sftp).is_none());
    }
}
