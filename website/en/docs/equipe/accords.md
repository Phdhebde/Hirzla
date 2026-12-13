---
title: Approvals and quorum
description: "Have several owners approve removing an owner or changing the quorum in a Hirzla shared locker: prepare, sign, apply."
---

# Approvals and quorum

In a shared locker, actions that could deprive an owner of their locker require the signed
approval of several owners: this is the **quorum**. A single compromised workstation therefore
cannot oust the other owners. Requests and approvals travel sealed through the server, which can
neither read nor sign them; each workstation verifies every signature. Available since version
1.0.0 (ADR 0044 and 0070).

## Actions that require approval { #les-actions-qui-exigent-un-accord }

| Action | Approval required |
| --- | --- |
| Remove an owner **more senior** than you in the locker | Yes |
| Change the role of an owner more senior than you | Yes |
| Change the locker's quorum | Yes, at the quorum in force |
| Remove a more recent owner, or change their role | No: the more senior owner acts alone |
| Any other action (add a member, change the role of a non-owner…) | No |

## The quorum { #le-quorum }

- The quorum is the number of owners who must approve the action, **including you**. It is
  **2** by default and can be set from 2 to 16, locker by locker.
- An approval can only come from **another owner** of the locker, who is neither the requester
  nor the member concerned.
- With only two owners, the more recent one therefore cannot remove the more senior one: a
  third owner is needed to sign.
- The members panel shows the quorum in force: “Quorum: N owners must approve the removal of a senior owner, a change of their role, or of the quorum.”

## Preparing a request { #preparer-une-demande }

1. Open the locker, then **Members and roles**.
2. On the line of the owner concerned, click **Request approval to remove them…** or **Request approval to change their role…** (these appear when the action requires approval; **Retirer**
   (*Remove*) is then greyed out, with the reason). For the quorum, click **Change the quorum…** and enter the **New quorum (owners who must approve)**.
3. In **Request the owners' approval**, click
   **Prepare the request**.

![Members panel: removing a more senior owner requires approval](/assets/captures/membres-accord-requis-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Members panel: removing a more senior owner requires approval](/assets/captures/membres-accord-requis-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

The application displays “Request prepared: 1 approval out of N (yours).”, then how it is sent:

- “It has been sent to the other owners through the server.”;
- or, if the server is unreachable, “elle partira à la prochaine synchronisation” (*it will be
  sent at the next synchronisation*);
- or, if this fails, an invitation to pass it on by copying (**Copy the request** button).

![Request prepared and sent to the other owners by the server](/assets/captures/demande-preparee-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Request prepared and sent to the other owners by the server](/assets/captures/demande-preparee-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

The member concerned is not notified by the server.

## Examining and signing a received request { #examiner-et-signer-une-demande-recue }

Requests arrive at synchronisation, in **Server › Approvals between owners › Requests to review**. Each one shows the
locker, the action, “Requested by…” with the requester's fingerprint, and
the “Targeted member”.

![Requests to examine in the Server view](/assets/captures/demandes-a-examiner-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Requests to examine in the Server view](/assets/captures/demandes-a-examiner-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

1. **Check in person** with the requester that the request really comes from them: call them or
   meet them.
2. Click **Review and sign**, read the action through again, then
   confirm. The application announces “Approval signed and returned to … through the server.”
3. To refuse, click **Decline**: the requester is notified of your refusal by the
   server.

![Examining a request before signing](/assets/captures/examiner-une-demande-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Examining a request before signing](/assets/captures/examiner-une-demande-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Your approval is signed by your workstation's key and is valid only for this request. If you
are the member concerned, or if you are no longer an owner of the locker, the request is
displayed without a sign button.

## Following and applying your request { #suivre-et-appliquer-votre-demande }

**Server › Approvals between owners › Your requests** lists your pending requests:

- “N approval(s) missing” until the quorum is reached, then “Quorum reached”;
- “Declined by …” if an owner has refused;
- the sending state (“Sent …”, “Not yet sent through the server”, “Waiting to be sent: the server is unreachable”);
- the buttons **Copy the request**, **Send** or **Resend**,
  **Apply** and **Abandon**.

When the quorum is reached:

1. Click **Apply**, then confirm. The operation is signed by your workstation with the
   approvals collected and sent to the server immediately.
2. The application announces “Request applied with the owners' approvals.”

![Your requests: quorum reached, the request can be applied](/assets/captures/accords-quorum-atteint-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Your requests: quorum reached, the request can be applied](/assets/captures/accords-quorum-atteint-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

**Abandon** forgets the request and the approvals already collected. A request does not
expire; the server keeps the approval mail for 30 days at most.

## Exchanging by copying, without going through the server { #echanger-par-copie-sans-passer-par-le-serveur }

Requests and approvals are also texts that you can pass on by other means (messaging, USB
stick). Expand **Exchange by copy, without the server**:

| Step | Who | Where |
| --- | --- | --- |
| Copy the request | Requester | **Copy the request**: a text that starts with `hirzla-demande:` |
| Sign | Other owner | **Sign a request received…** › paste the **Request received** › **Review** (locker, action, requester, member concerned) › **Sign** › **Copy the approval** |
| Return the approval | Other owner | A text that starts with `hirzla-accord:`, sent back to the requester |
| Add the approval | Requester | Paste into **Add an approval received** › **Add the approval**, then **Apply** |

![Sign an approval request dialogue, after examination](/assets/captures/signer-une-demande-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Sign an approval request dialogue, after examination](/assets/captures/signer-une-demande-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Signed approval, to be returned to the requester](/assets/captures/accord-signe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Signed approval, to be returned to the requester](/assets/captures/accord-signe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

An approval that has been altered, signed by someone who is not an owner, already counted or
intended for another request is refused: “Accord refusé : …” (*Approval refused: …*).

## On the command line { #en-ligne-de-commande }

```sh
hirzla accord preparer Atelier retrait MEMBRE      # or: role MEMBRE ROLE, quorum 3
hirzla accord envoyer ID
hirzla accord recues                               # requests to examine
hirzla accord repondre ID accepter                 # or refuser
hirzla accord liste Atelier
hirzla accord appliquer ID
hirzla accord voir 'hirzla-demande:…'              # by copying
hirzla accord signer 'hirzla-demande:…'
hirzla accord ajouter 'hirzla-accord:…'
hirzla accord annuler ID
```

`accord signer` signs without asking for confirmation: examine first with `accord voir`.
See [Server, devices, approvals](../cli/serveur.md).

!!! info "Next version"
    Available on the development branch, not yet in a released version (2.2.0).

On the development branch, an organisation policy is also approved through owners' approvals.
See [Account types and organisation policy](organisation.md).
