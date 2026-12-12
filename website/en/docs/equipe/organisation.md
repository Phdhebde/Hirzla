---
title: Account types and organisation policy
description: "Account types (internal, contractor, machine) and signed organisation policy in Hirzla Server mode: next version, command line only."
---

# Account types and organisation policy

Account types and the organisation policy let the owners of an organisation impose rules on the
vaults connected to their server: maximum lock delay, permitted unlock methods, export
forbidden, contractor expiry date. These functions (ADR 0086, batch A) are not part of **any
released version**: they exist on the development branch, on the command line only.

!!! info "Next version"
    Available on the development branch, not yet in a released version (2.2.0).

Everything that follows describes this branch. The desktop application has **no screen** for
these functions: it only displays the refusal messages they cause. Proposing a policy from the
application replies “Une politique d'organisation se propose avec « hirzla organisation ».”
(*An organisation policy is proposed with “hirzla organisation”.*).

## Account types { #types-de-compte }

| Type | For whom | Specifics |
| --- | --- | --- |
| Internal | Member of the organisation that runs the server | No expiry date |
| Contractor | External person, time-limited assignment | Expiry date possible |
| Machine | Automated agent (Hornn bastion, rotation) | Expiry date possible; a workstation refuses to give it the Owner or Manager role |

- An account without a type is treated as a **contractor with no expiry date**, the strictest
  type.
- The type is set by an **owner of the organisation**, not by the server administrator: the
  administrator creates the accounts (`hirzlad admin creer-compte`) but chooses neither type nor
  rule.
- **Expiry date**: once the date has passed, the server refuses the account's sessions, and the
  vault on its devices locks and refuses to unlock. Only removing the member from their lockers
  (the key is rotated) actually withdraws their access: the expiry date does not erase what they
  have already read.

## Policy locker { #casier-de-politique }

The types and the policy live in a **policy locker**: a shared locker with no secrets, whose
owners are those of the organisation, and in which every account is a Reader.

1. An owner creates it with `hirzla organisation creer-politique`. The command displays its
   identifier and its **fingerprint**.
2. The server administrator registers it once only:
   `hirzlad admin casier-de-politique --casier ID --empreinte EMPREINTE`.
3. Each workstation receives it and **pins** it on first contact; any other policy locker
   received afterwards is refused.
4. Each user compares the fingerprint with an owner or the administrator, through another
   channel, then confirms it: `hirzla organisation confirmer EMPREINTE`.

## Policy rules { #regles-de-la-politique }

A policy sets rules per account type. It is proposed by an owner and must gather the quorum of
the owners of the policy locker, like other [approvals](accords.md).

| File key | Rule | Values |
| --- | --- | --- |
| `verrouillage_max` | Maximum automatic lock delay | Seconds, 30 to 86,400 |
| `verrouillage_veille` | Locking on system sleep enforced | `oui` or `non` |
| `verrouillage_session` | Locking with the session enforced | `oui` or `non` |
| `methodes` | Permitted unlock methods | List from `mot-de-passe`, `tpm`, `touchid`, `fido2`, `hello`, `kit`, `empreinte-android`, `poste` |
| `presse_papiers_max` | Maximum clipboard clearing delay | Seconds, 5 to 600 |
| `copie_entre_coffres` | Copying secrets to another vault | `oui` or `non` |
| `export` | Encrypted export of a locker | `oui` or `non` |

- For each setting, the core applies the stricter of the rule and the vault's local setting.
  The local setting is not overwritten: it takes effect again if the rule is dropped.
- The master password and the recovery kit always remain permitted, so that a policy never
  makes a vault impossible to unlock.
- Without a policy, copying between vaults is forbidden; in any case, it does not yet exist in
  Hirzla.
- A policy that the workstation cannot read keeps the vault locked: “La politique de
  l'organisation n'est pas lisible par cette version de Hirzla : le coffre reste fermé.
  Mettez Hirzla à jour.” (*The organisation policy cannot be read by this version of Hirzla:
  the vault stays locked. Update Hirzla.*).
- An action refused by the policy displays “Refusé par la politique de l'organisation.”
  (*Refused by the organisation policy.*); an account that has reached its expiry date, “Votre
  compte a atteint son échéance : le coffre reste fermé. Demandez une prolongation à un
  propriétaire de l'organisation.” (*Your account has reached its expiry date: the vault stays
  locked. Ask an owner of the organisation for an extension.*).
- The policy only applies in Server mode. In Self mode, only local settings exist.

Example file for `hirzla organisation proposer`:

```ini
# Rules per account type
[interne]
verrouillage_max = 900
presse_papiers_max = 30

[prestataire]
verrouillage_max = 300
verrouillage_veille = oui
verrouillage_session = oui
methodes = mot-de-passe, fido2, kit
export = non
```

## Commands { #commandes }

| Command | Effect |
| --- | --- |
| `hirzla organisation politique` | Displays the policy applied to this vault: account type, expiry date, policy locker, rules, settings brought down. |
| `hirzla organisation creer-politique` | Creates the policy locker (once) and displays its identifier and fingerprint. |
| `hirzla organisation confirmer EMPREINTE` | Confirms the fingerprint of the policy locker, compared out of band. |
| `hirzla organisation comptes` | Lists the accounts and their types (owners). |
| `hirzla organisation type MEMBRE interne\|prestataire\|machine [--echeance DATE]` | Gives an account its type. `DATE`: `AAAA-MM-JJ` (end of day, UTC) or `AAAA-MM-JJTHH:MMZ`. |
| `hirzla organisation proposer FICHIER` | Prepares a policy and writes the `hirzla-demande:…` request to be signed by other owners. |

See [Server, devices, approvals](../cli/serveur.md).

## Compatibility { #compatibilite }

Once the policy locker has been registered, `hirzlad` produces version 2 invitation links, which
Hirzla 2.2.0 refuses. The administrator can still produce a link in the old version with
`hirzlad invitation --v1`.

## Limitations { #limites }

!!! warning "Limitation"
    The policy is signed and verified, but it is the core on each workstation that applies it:
    it is a rule for honest clients, not a security boundary. A modified client ignores it.

!!! warning "Not yet available"
    Specified (ADR 0084 and ADR 0086, batch B) but not yet coded: approval devices and approval
    from another device before each unsealing. The file keys `approbation`,
    `approbateur_distinct` and `grace_max` are accepted but not applied. The application's
    “Organisation” screens are not coded either.
