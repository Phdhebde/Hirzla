---
title: What to do after a password breach
h1: What should you do after a password breach?
description: The steps to take after a password breach or data leak, for you and for a team, in order of priority, with the guidance of French public bodies.
answer: After a breach, first change the affected password and every password identical to it, starting with your email account, then turn on two-factor authentication and check the active sessions. Then stay alert to fraudulent messages that exploit the stolen data.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 9
translationOf: apres-une-fuite-de-mots-de-passe
productLinks:
  - href: /en/password-generator/
    label: Generate a strong new password
  - href: /en/business/
    label: Hirzla for teams and businesses
  - href: /en/server/
    label: Revocation, key rotation and audit log with the server
related:
  - en/totp-and-passkeys
  - en/sharing-passwords-with-a-team
  - en/anssi-cnil-recommendations
sources:
  - label: Cybermalveillance.gouv.fr, Personal data breach or leak, what to do? (in French)
    href: https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles
  - label: Cybermalveillance.gouv.fr, Account hacking, what to do? (in French)
    href: https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/piratage-de-compte
  - label: CNIL, Data leak or theft, how to know whether it concerns you and what can you do? (in French)
    href: https://www.cnil.fr/fr/conseils-fuite-vol-donnees
  - label: CNIL, Exposure of 16 billion usernames and passwords, what to do? (in French)
    href: https://www.cnil.fr/fr/exposition-de-16-milliards-didentifiants-et-des-mots-de-passe-que-faire
  - label: ANSSI, Recommendations on multi-factor authentication and passwords (ANSSI-PG-078, 2021, in French)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: Have I Been Pwned (third-party service)
    href: https://haveibeenpwned.com/
---

Receiving an email announcing that a service has “suffered a security incident” is nothing unusual: database leaks are frequent. The good news is that the response is well known and comes down to a few steps. This guide ranks them in order of priority, first for an individual and then for a team, and points to the public resources worth consulting.

## Where should you start?

Start by changing the password that leaked, then every identical or near-identical password used elsewhere. Reuse is what turns a leak from a small website into access to your email or your bank: attackers automatically try stolen username and password pairs on other services.

The list, in order:

1. **Change the password of the affected service**, through the official website or app, never through a link received in a message.
2. **Change every identical password**, and those that differ only by a digit or a symbol. Start with your **main email account**: it can be used to reset almost all your other accounts.
3. **Turn on two-factor authentication** wherever it is offered, preferably with an app or a security key rather than by text message (see our guide to [TOTP codes and passkeys](/en/guides/totp-and-passkeys/)).
4. **Check the sessions and connected devices** in the account settings, and sign out anything you do not recognise. Otherwise, an attacker who is already signed in can stay signed in after the password change.
5. **Check the recovery options**: backup email address, phone number, forwarding rules on your mailbox. Remove anything that is not yours.
6. **Update your password manager** with the new values, so that you do not go back to the old one by mistake.

The new password must be **unique and random**. A [password generator](/en/password-generator/) does this better than you can, and a password manager remembers it for you.

## How can you tell whether you are affected?

The most reliable source is the organisation that suffered the breach. When a data breach exposes you to a high risk, it must inform you. You can also ask it directly.

Independent online services catalogue published breaches. The best known, [Have I Been Pwned](https://haveibeenpwned.com/), lets you check whether an email address appears in the breaches it has loaded, and sign up to be notified of future ones. Its “Pwned Passwords” feature lets you check whether a password has already circulated without sending it in full: only the first characters of its SHA-1 hash leave your browser (a model known as k-anonymity).

Two precautions:

- The CNIL (the French data protection authority) notes that some websites claim to hold the stolen data and to be able to tell you whether you are affected, and **advises against using them** ([CNIL advice after a breach](https://www.cnil.fr/fr/conseils-fuite-vol-donnees), in French). If you use a third-party service, choose it with your eyes open and never give it a password in plain text.
- Not appearing in a search database proves nothing: not every breach is published. If a service you use announces a breach, act without waiting for confirmation.

## Why be wary of messages in the following weeks?

Because the stolen data is used to make phishing convincing. A fraudster who knows your name, your address or your recent purchases can pose as your bank, a delivery company or the service itself, and push you to “confirm” a code or a password.

The habits recommended by [cybermalveillance.gouv.fr](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles) (the French government’s cyber-assistance platform, in French):

- check the identity of the person contacting you by calling them back on their official contact details, not those given in the message;
- take your time, especially if you are being pressed to act;
- never give a code received by text message, or a two-factor authentication code, to someone who calls you.

A password manager helps here too: if it only fills in your credentials on the exact address saved, a fake page on a lookalike domain will receive nothing.

## What if banking or identity data has leaked?

If your bank details are part of the breach, alert your bank, keep an eye on your accounts and dispute any transaction you do not recognise. If your data is used fraudulently, keep the evidence (messages, website addresses, screenshots) and, in France, file a complaint with the police, the gendarmerie or in writing to the public prosecutor (*procureur de la République*).

If you believe the organisation did not protect your data adequately, you can lodge a complaint with the CNIL. The fact sheets from [cybermalveillance.gouv.fr on data breaches](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles) and on [account hacking](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/piratage-de-compte) (in French) detail each step and the helpline numbers.

## What should a team or a business do?

In a team, a breach triggers three workstreams: renewing the exposed secrets, cutting off access that should no longer exist, and understanding what happened. ANSSI (the French national cybersecurity agency) is explicit on the first point: if an authentication system is suspected or known to be compromised, all the passwords concerned must be renewed immediately, “within the day” (recommendation R26 of its [guide on authentication](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf), in French).

| Workstream | What to do |
| --- | --- |
| Rotation | Change, on the services themselves, every shared password that may have been exposed, starting with privileged accounts |
| Revocation | Remove the people and devices that no longer need access to the secrets; renew the keys that protect shared secrets |
| Audit | Establish who had access to what, and since when, from a reliable log |
| Notification | Inform the people concerned; for a data controller, assess the obligation to notify the CNIL |

One point that is often forgotten: **removing someone from a tool does not take away what they have already read.** If a person or a compromised device may have seen a password, the only real protection is to change that password on the service. The guide [sharing passwords with a team](/en/guides/sharing-passwords-with-a-team/) looks at how to organise access.

## How does Hirzla help, and where does it stop?

Hirzla makes it easier to put things back in order, but it does not detect breaches for you. It makes no outgoing network call that you have not configured: so it queries no online checking service, which is a design choice, not an oversight.

What it brings day to day:

- **Unique passwords** thanks to the generator, which confines a breach to the one service affected.
- **A version history** for each secret, so you can retrieve the old value while you change it everywhere.
- **Filling limited to the exact address**, over `https`, and only when you ask, through the browser extension.

In a team, with a self-hosted `hirzlad` server:

- **Removing a member** renews the locker key and reseals the secrets under the new key. The documentation points out that anyone who could read could copy, so you must then change the passwords concerned on the services (see the [sharing documentation](https://docs.hirzla.fr/en/equipe/casiers-partages/)).
- **Revoking a device** that is lost or compromised also rotates the locker keys; since version 2.1.0, the revoked device erases its shared lockers the next time it connects. This is a cooperative measure: a device that stays offline does not apply it.
- **The key transparency log** flags an unknown device enrolled in your name.
- **The audit log**, chained and signed, lets you reconstruct who did what, without containing any secret value; the Auditor role can consult it without seeing the passwords.

If it is your master password that may have been exposed, change it in the application settings (see the [secrets documentation](https://docs.hirzla.fr/en/utiliser/secrets/)). If it is your workstation that has been compromised by malware, changing the master password is not enough: treat the secrets opened on that workstation as exposed, and change them on the services.

Nor does Hirzla prevent a poorly secured website from leaking your password: no password manager can. It only ensures that this password is valid for that one website alone.
