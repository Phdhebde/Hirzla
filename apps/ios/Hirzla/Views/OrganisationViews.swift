import SwiftUI

/// Under a setting the organisation decides (ADR 0086 § 3).
struct ImposedNote: View {
    var body: some View {
        Text("Imposé par l'organisation").font(Theme.ui(14)).foregroundStyle(Theme.secondary)
            .accessibilityIdentifier("org.imposed")
    }
}

/// The organisation in the settings: the kind of this account, and the way to its screen.
struct OrganisationSection: View {
    let overview: OrgOverview

    var body: some View {
        Section {
            NavigationLink {
                OrganisationView()
            } label: {
                LabeledContent("Type de compte", value: overview.kindName)
            }
            .accessibilityIdentifier("settings.organisation")
        } header: {
            Text("Organisation").font(Theme.ui(13)).textCase(nil)
        } footer: {
            Text("Le type de votre compte et les règles que votre organisation impose à ce coffre.")
        }
    }
}

/// The last refusal, or what the last action did.
private struct OrgBanner: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        if let message = model.message {
            MessageBanner(text: message).listRowBackground(Color.clear)
        } else if let notice = model.notice {
            Label(notice, systemImage: "checkmark")
                .font(Theme.ui(15))
                .accessibilityIdentifier("org.notice")
        }
    }
}

/// Secondary text of a form.
private struct Note: View {
    let text: String

    init(_ text: String) { self.text = text }

    var body: some View {
        Text(text).font(Theme.ui(14)).foregroundStyle(Theme.secondary)
    }
}

/// « Organisation » (ADR 0086, `docs/api-locale.md` § 27.5): this account, the policy locker,
/// the rules applied and, for an owner, the accounts and the policy. The core applies the
/// rules; this screen only shows what it answers.
struct OrganisationView: View {
    @Environment(AppModel.self) private var model
    @State private var typed = ""
    @State private var creating = false

    var body: some View {
        Form {
            OrgBanner()
            if let overview = model.organisation {
                account(overview)
                locker(overview)
                rules(overview)
                if overview.owner { management }
            }
        }
        .navigationTitle("Organisation")
        .navigationBarTitleDisplayMode(.inline)
        .refreshable { await model.loadOrganisation() }
        .onDisappear { model.notice = nil }
        .confirmationDialog("Créer le casier de politique ?", isPresented: $creating, titleVisibility: .visible) {
            Button("Créer") { Task { await model.createPolicyLocker() } }
        } message: {
            Text(
                "Une organisation n'a qu'un casier de politique, et le serveur ne pourra plus en changer une fois désigné. Vous en serez propriétaire."
            )
        }
    }

    private func account(_ o: OrgOverview) -> some View {
        Section {
            ForEach(o.alerts, id: \.self) { alert in
                Label(alert, systemImage: "exclamationmark.triangle.fill").foregroundStyle(Theme.alertText)
            }
            LabeledContent("Type de compte", value: o.kindName)
            if let end = o.notAfterMs {
                LabeledContent("Échéance", value: Date(milliseconds: end).longDay)
            }
        }
    }

    @ViewBuilder
    private func locker(_ o: OrgOverview) -> some View {
        Section {
            if let locker = o.locker {
                VStack(alignment: .leading, spacing: 4) {
                    Note("Identifiant")
                    Text(locker.id).font(Theme.mono(15)).textSelection(.enabled)
                }
                VStack(alignment: .leading, spacing: 4) {
                    Note("Empreinte")
                    Text(locker.fingerprint.grouped).font(Theme.mono(15)).textSelection(.enabled)
                        .accessibilityIdentifier("org.fingerprint")
                }
                Label(
                    locker.verified ? "Empreinte vérifiée" : "Empreinte à vérifier",
                    systemImage: locker.verified ? "checkmark.square.fill" : "exclamationmark.triangle.fill")
                if !locker.verified {
                    TextField("Empreinte transmise par l'administrateur", text: $typed)
                        .font(Theme.mono(15))
                        .textInputAutocapitalization(.characters)
                        .autocorrectionDisabled()
                        .accessibilityIdentifier("org.confirm.fingerprint")
                    Button("Confirmer l'empreinte") {
                        Task { if await model.confirmPolicyLocker(fingerprint: typed) { typed = "" } }
                    }
                    .disabled(typed.isEmpty || model.busy)
                    .accessibilityIdentifier("org.confirm")
                }
            } else {
                Text("Ce coffre ne connaît pas encore de casier de politique.")
                Button("Créer le casier de politique…") { creating = true }
                    .disabled(model.busy)
                    .accessibilityIdentifier("org.create")
            }
        } header: {
            Text("Casier de politique").font(Theme.ui(13)).textCase(nil)
        } footer: {
            if let locker = o.locker {
                if !locker.verified {
                    Text(
                        "Les règles s'appliquent déjà. Comparez l'empreinte ci-dessus avec celle que l'administrateur vous a transmise par un autre canal, de vive voix, par téléphone ou sur papier. Si elles diffèrent, ne confirmez pas et prévenez-le."
                    )
                } else if o.owner {
                    Text(
                        "Donnez cet identifiant et cette empreinte à l'administrateur du serveur : il désigne le casier aux autres appareils. Donnez aussi l'empreinte aux membres, par un autre canal, pour qu'ils la confirment."
                    )
                }
            } else {
                Text(
                    "Si vous gérez les comptes de votre organisation, créez-le une seule fois. Sinon, attendez que l'administrateur le désigne : il arrivera à une prochaine synchronisation."
                )
            }
        }
    }

    private func rules(_ o: OrgOverview) -> some View {
        Section {
            if !o.received {
                Note(
                    "Politique de l'organisation pas encore reçue : les règles par défaut d'un prestataire s'appliquent."
                )
            }
            if o.rules.isEmpty { Text("Aucune contrainte.") }
            ForEach(o.rules) { rule in
                VStack(alignment: .leading, spacing: 4) {
                    Text(rule.name)
                    Text(rule.value).foregroundStyle(Theme.secondary)
                    if let local = rule.local {
                        Note("Imposé par l'organisation. Votre réglage : \(local).")
                    }
                }
            }
            if let later = o.notApplied { Note(later) }
        } header: {
            Text("Règles appliquées sur cet appareil").font(Theme.ui(13)).textCase(nil)
        } footer: {
            Text("Hirzla applique ces règles sur chaque appareil. Un logiciel modifié pourrait les ignorer.")
        }
    }

    private var management: some View {
        Section {
            NavigationLink("Comptes") { OrgAccountsView() }
                .accessibilityIdentifier("org.accounts")
            NavigationLink("Politique de l'organisation") { OrgPolicyView() }
                .accessibilityIdentifier("org.policy")
        } header: {
            Text("Comptes et politique").font(Theme.ui(13)).textCase(nil)
        } footer: {
            Text(
                "Vous êtes propriétaire du casier de politique : vous fixez le type de chaque compte et proposez les règles de l'organisation."
            )
        }
    }
}

/// An account's name and the fingerprint of its key.
private struct AccountLabel: View {
    let account: OrgAccount

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(account.me ? "\(account.label) (vous)" : account.label).font(Theme.ui(17, .medium))
            if let fingerprint = account.fingerprint {
                Text(fingerprint.grouped).font(Theme.mono(13)).foregroundStyle(Theme.secondary)
            }
        }
    }
}

/// The kind of an account and its deadline, to choose.
private struct KindFields: View {
    @Binding var draft: KindDraft

    var body: some View {
        Picker("Type de compte", selection: $draft.kind) {
            ForEach(AccountKind.offered) { Text($0.name).tag($0) }
        }
        // An internal account has no deadline (`docs/api-locale.md` § 27.2).
        if draft.kind != .internal {
            Toggle("Échéance", isOn: $draft.limited)
            if draft.limited {
                DatePicker("Dernier jour", selection: $draft.deadline, displayedComponents: .date)
            }
        }
    }
}

/// The accounts of the organisation: their kind, their deadline, those that expired.
struct OrgAccountsView: View {
    @Environment(AppModel.self) private var model
    @State private var drafts: [String: KindDraft] = [:]
    @State private var search = ""
    @State private var found: [OrgAccount] = []

    private var published: [OrgAccount] { (model.management?.accounts ?? []).filter(\.published) }
    private var unpublished: [OrgAccount] { (model.management?.accounts ?? []).filter { !$0.published } }

    /// « Internal » is proposed for an account without a kind (ADR 0086 § 1).
    private func draft(_ account: OrgAccount) -> Binding<KindDraft> {
        Binding(
            get: { drafts[account.member] ?? KindDraft() },
            set: { drafts[account.member] = $0 })
    }

    var body: some View {
        Form {
            OrgBanner()
            if model.management == nil {
                if model.busy { ProgressView() }
            } else {
                Section {
                    if published.isEmpty { Text("Aucun type de compte publié.") }
                    ForEach(published) { account in
                        NavigationLink {
                            OrgAccountView(member: account.member)
                        } label: {
                            VStack(alignment: .leading, spacing: 4) {
                                AccountLabel(account: account)
                                Text(account.kindText).font(Theme.ui(14))
                                    .foregroundStyle(account.expired ? Theme.alertText : Theme.secondary)
                            }
                        }
                        .accessibilityIdentifier("org.account.\(account.label)")
                    }
                }
                if !unpublished.isEmpty { withoutKind }
                add
            }
        }
        .navigationTitle("Comptes")
        .navigationBarTitleDisplayMode(.inline)
        .task { if model.management == nil { await model.openManagement() } }
    }

    private var withoutKind: some View {
        Section {
            ForEach(unpublished) { account in
                AccountLabel(account: account)
                KindFields(draft: draft(account))
            }
            Button(unpublished.count == 1 ? "Publier ce type" : "Publier ces \(unpublished.count) types") {
                let choices = unpublished.map { (account: $0, draft: drafts[$0.member] ?? KindDraft()) }
                Task { if await model.publishKinds(choices) { drafts = [:] } }
            }
            .disabled(model.busy)
            .accessibilityIdentifier("org.publish")
        } header: {
            Text("\(counted(unpublished.count, "compte", "comptes")) sans type publié").font(Theme.ui(13)).textCase(nil)
        } footer: {
            Text("D'ici là, ils sont traités comme des prestataires. Vérifiez chaque type avant de publier.")
        }
    }

    private var add: some View {
        Section {
            TextField("Nom ou identifiant", text: $search)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .accessibilityIdentifier("org.search")
            Button("Chercher") { Task { found = await model.findAccounts(search) ?? [] } }
                .disabled(search.isEmpty || model.busy)
            ForEach(found) { account in
                AccountLabel(account: account)
                KindFields(draft: draft(account))
                Button("Publier") {
                    let choice = (account: account, draft: drafts[account.member] ?? KindDraft())
                    Task {
                        if await model.publishKinds([choice]) {
                            found = []
                            search = ""
                        }
                    }
                }
                .disabled(model.busy)
            }
        } header: {
            Text("Ajouter un compte").font(Theme.ui(13)).textCase(nil)
        } footer: {
            Text("Pour un compte qui n'est encore dans aucun de vos casiers partagés.")
        }
    }
}

extension OrgAccount {
    /// « Prestataire, jusqu'au 31 mars 2027 ».
    var kindText: String {
        guard let end = notAfterMs else { return kindName }
        let day = Date(milliseconds: end).longDay
        return expired ? "\(kindName), échu le \(day)" : "\(kindName), jusqu'au \(day)"
    }
}

/// One account: its kind to change and, once expired, its removal from the shared lockers.
struct OrgAccountView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let member: String
    @State private var draft: KindDraft?
    @State private var removing = false

    private var account: OrgAccount? { model.management?.accounts.first { $0.member == member } }

    var body: some View {
        Form {
            OrgBanner()
            if let account {
                Section {
                    AccountLabel(account: account)
                    Text(account.kindText)
                        .foregroundStyle(account.expired ? Theme.alertText : Theme.secondary)
                }
                Section {
                    KindFields(draft: choice(account))
                    Button("Publier") {
                        let chosen = (account: account, draft: choice(account).wrappedValue)
                        Task { if await model.publishKinds([chosen]) { dismiss() } }
                    }
                    .disabled(model.busy)
                    .accessibilityIdentifier("org.account.publish")
                } header: {
                    Text("Modifier le type ou l'échéance").font(Theme.ui(13)).textCase(nil)
                }
                if account.expired, account.lockers > 0 { removal(account) }
            }
        }
        .navigationTitle(account?.label ?? "Compte")
        .navigationBarTitleDisplayMode(.inline)
    }

    private func choice(_ account: OrgAccount) -> Binding<KindDraft> {
        Binding(
            get: { draft ?? KindDraft(kind: account.kind, notAfterMs: account.notAfterMs) },
            set: { draft = $0 })
    }

    private func removal(_ account: OrgAccount) -> some View {
        Section {
            Button("Retirer de \(counted(account.lockers, "casier", "casiers"))…", role: .destructive) { removing = true }
                .disabled(model.busy)
                .accessibilityIdentifier("org.account.remove")
                .confirmationDialog(
                    "Retirer \(account.label) des casiers partagés ?", isPresented: $removing, titleVisibility: .visible
                ) {
                    Button("Retirer", role: .destructive) { Task { await model.removeExpired(account) } }
                } message: {
                    Text(
                        "Le compte perd son accès aux casiers partagés où vous pouvez le retirer, et leur clé change. Il garde ce qu'il a déjà lu : changez ces mots de passe. Il reste connu du casier de politique, qui porte son échéance."
                    )
                }
        }
    }
}

/// A policy in plain words, kind by kind: what an approver reads before signing.
private struct PolicyText: View {
    let kinds: [KindLines]

    var body: some View {
        ForEach(kinds) { kind in
            VStack(alignment: .leading, spacing: 4) {
                Text(kind.name).font(Theme.ui(17, .medium))
                if kind.rules.isEmpty { Note("Aucune contrainte.") }
                ForEach(kind.rules) { rule in
                    Text("\(rule.name) : \(rule.value)").font(Theme.ui(15))
                }
            }
        }
    }
}

/// The policy: those waiting for approvals, then the form of the one in force.
struct OrgPolicyView: View {
    @Environment(AppModel.self) private var model
    @State private var draft: PolicyDraft?
    @State private var proposing = false

    var body: some View {
        Form {
            OrgBanner()
            if let management = model.management {
                ForEach(management.received) { ReceivedSection(received: $0) }
                ForEach(management.proposals) { ProposalSection(proposal: $0) }
                ForEach(management.form) { form in kind(form, of: management) }
                send(management)
            } else if model.busy {
                ProgressView()
            }
        }
        .navigationTitle("Politique")
        .navigationBarTitleDisplayMode(.inline)
        .task { if model.management == nil { await model.openManagement() } }
    }

    /// The form as typed, or the policy in force.
    private func current(_ management: OrgManagement) -> PolicyDraft {
        draft ?? PolicyDraft(management.form)
    }

    private func kind(_ form: KindForm, of management: OrgManagement) -> some View {
        Section {
            DisclosureGroup(form.name) {
                ForEach(form.fields) { field in
                    if current(management).shows(field, of: form.kind) {
                        PolicyFieldView(
                            field: field,
                            values: Binding(
                                get: { current(management)[form.kind, field.id] },
                                set: { values in
                                    var next = current(management)
                                    next[form.kind, field.id] = values
                                    draft = next
                                }))
                    }
                }
                if let kept = form.kept { Note(kept) }
            }
        }
    }

    private func send(_ management: OrgManagement) -> some View {
        Section {
            Button("Proposer cette politique…") { proposing = true }
                // The core counts two owners at least for a policy.
                .disabled(model.busy || management.owners < 2)
                .accessibilityIdentifier("org.propose")
                .confirmationDialog("Proposer cette politique ?", isPresented: $proposing, titleVisibility: .visible) {
                    Button("Proposer") {
                        let sent = current(management)
                        Task { if await model.propose(sent) { draft = nil } }
                    }
                } message: {
                    Text(
                        "Les autres propriétaires du casier de politique la recevront par le serveur, avec ses règles. Elle ne s'applique qu'une fois approuvée, puis publiée."
                    )
                }
        } footer: {
            if management.owners < 2 {
                Text(
                    "Une politique exige l'accord de deux propriétaires. Donnez d'abord le rôle de propriétaire du casier de politique à une deuxième personne, depuis Serveur › Casiers partagés sur un poste."
                )
            } else {
                Text(
                    "Les règles se fixent par type de compte. Une proposition remplace toute la politique en vigueur ; un autre propriétaire au moins doit l'approuver."
                )
            }
        }
    }
}

/// One field of the form of a policy.
private struct PolicyFieldView: View {
    let field: PolicyField
    @Binding var values: [String]

    private var single: Binding<String> {
        Binding(get: { values.first ?? "" }, set: { values = [$0] })
    }

    private func member(_ value: String) -> Binding<Bool> {
        Binding(
            get: { values.contains(value) },
            set: { on in
                values.removeAll { $0 == value }
                if on { values.append(value) }
            })
    }

    var body: some View {
        switch field.input {
        case .choice:
            Picker(field.label, selection: single) {
                ForEach(field.options) { Text($0.label).tag($0.value) }
            }
        case .set:
            Text(field.label).font(Theme.ui(17, .medium))
            ForEach(field.options) { Toggle($0.label, isOn: member($0.value)) }
        case .text:
            TextField(field.label, text: single)
                .font(Theme.mono(15))
                .keyboardType(.URL)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
        }
        if let help = field.help { Note(help) }
    }
}

/// A policy proposed by another owner, to approve or decline.
private struct ReceivedSection: View {
    @Environment(AppModel.self) private var model
    let received: PolicyReceived
    @State private var approving = false
    @State private var declining = false

    private var voice: String {
        received.issuerVerified
            ? "Avant d'approuver, vérifiez de vive voix auprès de \(received.issuerLabel) que la demande vient bien de cette personne."
            : "L'empreinte de \(received.issuerLabel) n'a jamais été comparée sur cet appareil. Comparez-la de vive voix avant d'approuver."
    }

    var body: some View {
        Section {
            if let fingerprint = received.issuerFingerprint {
                Text(fingerprint.grouped).font(Theme.mono(13)).textSelection(.enabled)
            }
            PolicyText(kinds: received.rules)
            Button("Approuver") { approving = true }
                .disabled(!received.canSign || model.busy)
                .accessibilityIdentifier("org.approve")
                .confirmationDialog("Approuver cette politique ?", isPresented: $approving, titleVisibility: .visible) {
                    Button("Approuver") { Task { await model.respond(to: received, accept: true) } }
                } message: {
                    Text(voice)
                }
            Button("Refuser", role: .destructive) { declining = true }
                .disabled(model.busy)
                .confirmationDialog("Refuser cette politique ?", isPresented: $declining, titleVisibility: .visible) {
                    Button("Refuser", role: .destructive) {
                        Task { await model.respond(to: received, accept: false) }
                    }
                } message: {
                    Text("\(received.issuerLabel) sera prévenu de votre refus par le serveur.")
                }
        } header: {
            Text("Politique proposée par \(received.issuerLabel)").font(Theme.ui(13)).textCase(nil)
        } footer: {
            Text(voice)
        }
    }
}

/// A policy proposed from this iPhone: its approvals, then its publication.
private struct ProposalSection: View {
    @Environment(AppModel.self) private var model
    let proposal: PolicyProposal
    @State private var cancelling = false

    var body: some View {
        Section {
            if !proposal.sent { Note("Pas encore envoyée aux autres propriétaires.") }
            if proposal.declined > 0 {
                Text("\(counted(proposal.declined, "propriétaire a refusé", "propriétaires ont refusé")).")
                    .foregroundStyle(Theme.alertText)
            }
            PolicyText(kinds: proposal.rules)
            if proposal.approved {
                Button("Publier la politique") { Task { await model.proceed(proposal, .apply) } }
                    .disabled(model.busy)
                    .accessibilityIdentifier("org.apply")
            } else {
                Button("Renvoyer la demande") { Task { await model.proceed(proposal, .send) } }
                    .disabled(model.busy)
            }
            Button("Abandonner", role: .destructive) { cancelling = true }
                .disabled(model.busy)
                .confirmationDialog(
                    "Abandonner cette proposition ?", isPresented: $cancelling, titleVisibility: .visible
                ) {
                    Button("Abandonner", role: .destructive) { Task { await model.proceed(proposal, .cancel) } }
                } message: {
                    Text("Les accords déjà reçus sont perdus. La politique en vigueur ne change pas.")
                }
        } header: {
            Text("Politique proposée : \(proposal.counted) sur \(proposal.required) accords")
                .font(Theme.ui(13)).textCase(nil)
        }
    }
}
