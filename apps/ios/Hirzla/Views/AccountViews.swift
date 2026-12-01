import SwiftUI

/// The state of a vault by its shape as much as its colour (`brand/README.md`): a square
/// when locked, a Braise disc when open.
struct VaultStateMark: View {
    let open: Bool

    var body: some View {
        Group {
            if open {
                Circle().fill(Theme.braise)
            } else {
                Rectangle().fill(Theme.text)
            }
        }
        .frame(width: 9, height: 9)
        .accessibilityLabel(open ? "ouvert" : "verrouillé")
    }
}

/// The active vault's name, and the menu to change vault, add one or join an account.
struct VaultSwitcher: View {
    @Environment(AppModel.self) private var model
    @Binding var creating: Bool
    @Binding var enrolling: Bool

    var body: some View {
        Menu {
            Section("Coffres") {
                ForEach(model.vaults) { vault in
                    Button {
                        Task { await model.select(vault) }
                    } label: {
                        Label(
                            vault.alias + (vault.isOpen ? " · ouvert" : ""),
                            systemImage: vault.active ? "checkmark" : (vault.isOpen ? "lock.open" : "lock"))
                    }
                    .accessibilityIdentifier("switcher.\(vault.alias)")
                }
            }
            Button("Nouveau coffre…", systemImage: "plus") { creating = true }
                .accessibilityIdentifier("switcher.new")
            Button("Rejoindre un compte…", systemImage: "person.badge.plus") { enrolling = true }
                .accessibilityIdentifier("switcher.join")
        } label: {
            HStack(spacing: 6) {
                VaultStateMark(open: model.phase == .unlocked)
                Text(model.status?.alias ?? "Coffre").font(Theme.ui(17, .medium)).lineLimit(1)
                Image(systemName: "chevron.down").font(.caption.weight(.semibold))
            }
            .foregroundStyle(Theme.text)
        }
        .accessibilityIdentifier("vault.switcher")
    }
}

/// One more vault on this iPhone: a name and its own master password (ADR 0085).
struct NewVaultView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var alias = ""
    @State private var password = ""
    @State private var confirmation = ""

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    if let message = model.message { MessageBanner(text: message) }
                    MasterField(
                        label: "Mot de passe maître", text: $password, identifier: "newvault.password",
                        creating: true)
                    MasterField(
                        label: "Confirmation", text: $confirmation, identifier: "newvault.confirmation",
                        creating: true)
                    Text("12 caractères au moins. Chaque coffre a son propre mot de passe ; il ne peut pas être récupéré.")
                        .font(Theme.ui(14)).foregroundStyle(Theme.secondary)
                    // After the secure fields, on purpose: a text field just before them is
                    // taken by the system's password AutoFill for a user name, and the first
                    // secure field then keeps only the last character typed.
                    TextField("Nom du coffre (Travail, Famille…)", text: $alias)
                        .textContentType(.nickname)
                        .padding(14)
                        .background(Theme.surface, in: RoundedRectangle(cornerRadius: 12))
                        .accessibilityIdentifier("newvault.alias")
                    Text("Le nom se lit sans ouvrir le coffre : il ne doit rien révéler de secret.")
                        .font(Theme.ui(14)).foregroundStyle(Theme.secondary)
                    // The main action of the zone, as a pill (`brand/README.md`).
                    Button(action: create) {
                        if model.busy { ProgressView().tint(Theme.primaryText) } else { Text("Créer le coffre") }
                    }
                    .buttonStyle(PrimaryButtonStyle())
                    .disabled(model.busy || alias.isEmpty || password.isEmpty)
                    .accessibilityIdentifier("newvault.create")
                }
                .padding(24)
            }
            .navigationTitle("Nouveau coffre")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Annuler") { dismiss() } }
            }
        }
        .onDisappear {
            password = ""
            confirmation = ""
        }
    }

    private func create() {
        Task {
            if await model.createAnother(alias: alias, password: password, confirmation: confirmation) {
                password = ""
                confirmation = ""
                dismiss()
            }
        }
    }
}

/// Joins this iPhone to the account of a server (ADR 0081), in the four steps of Android.
struct EnrolView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var link = ""
    @State private var alias = ""
    @State private var password = ""
    @State private var confirmation = ""

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 18) {
                    if let message = model.message { MessageBanner(text: message) }
                    switch model.enrolment {
                    case nil: linkStep
                    case .code(let code): codeStep(code)
                    case .compare(let fingerprint): compareStep(fingerprint)
                    case .password: passwordStep
                    }
                }
                .padding(24)
            }
            .navigationTitle("Rejoindre mon compte")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Annuler") {
                        Task {
                            if model.enrolment != nil { await model.enrolCancel() }
                            dismiss()
                        }
                    }
                    .accessibilityIdentifier("enrol.cancel")
                }
            }
        }
        .interactiveDismissDisabled(model.enrolment != nil)
        .onDisappear {
            password = ""
            confirmation = ""
        }
    }

    private func step(_ n: Int, _ title: String) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text("Étape \(n) sur 4").font(Theme.ui(13)).foregroundStyle(Theme.secondary)
            Text(title).font(Theme.ui(24, .medium, relativeTo: .title))
        }
    }

    private var linkStep: some View {
        VStack(alignment: .leading, spacing: 18) {
            step(1, "Rejoindre mon compte")
            Text(
                "Cet iPhone devient un appareil de votre compte : il reçoit vos casiers partagés. Collez le lien d'invitation du serveur (il commence par « hirzla-invitation: »)."
            )
            .font(Theme.ui(16)).foregroundStyle(Theme.secondary)
            TextField("Lien d'invitation", text: $link, axis: .vertical)
                .font(Theme.mono(14))
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .lineLimit(2...5)
                .padding(14)
                .background(Theme.surface, in: RoundedRectangle(cornerRadius: 12))
                .accessibilityIdentifier("enrol.link")
            if !model.vaults.isEmpty {
                TextField("Nom du nouveau coffre", text: $alias)
                    .padding(14)
                    .background(Theme.surface, in: RoundedRectangle(cornerRadius: 12))
                    .accessibilityIdentifier("enrol.alias")
            }
            Button("Continuer") {
                Task { await model.enrolStart(link: link, alias: alias.isEmpty ? nil : alias) }
            }
            .buttonStyle(PrimaryButtonStyle())
            .disabled(model.busy || link.isEmpty || (!model.vaults.isEmpty && alias.isEmpty))
            .accessibilityIdentifier("enrol.start")
        }
    }

    private func codeStep(_ code: String) -> some View {
        VStack(alignment: .leading, spacing: 18) {
            step(2, "Code de cet iPhone")
            Text(code)
                .font(Theme.mono(30, relativeTo: .largeTitle))
                .textSelection(.enabled)
                .frame(maxWidth: .infinity)
                .padding(.vertical, 20)
                .background(Theme.surface, in: RoundedRectangle(cornerRadius: 12))
                .accessibilityIdentifier("enrol.code")
            Text(
                "Sur votre poste, ouvrez Serveur › Ajouter un appareil (ou « hirzla appareil ajouter ») et saisissez ce code. Il expire dans 10 minutes. Gardez Hirzla à l'écran jusqu'à la fin."
            )
            .font(Theme.ui(16)).foregroundStyle(Theme.secondary)
            HStack(spacing: 10) {
                ProgressView()
                Text("En attente du poste…").font(Theme.ui(16))
            }
        }
        .task(id: code) {
            while !Task.isCancelled, case .code = model.enrolment {
                await model.enrolPoll()
                try? await Task.sleep(for: .seconds(3))
            }
        }
    }

    private func compareStep(_ fingerprint: String) -> some View {
        VStack(alignment: .leading, spacing: 18) {
            step(3, "Comparez l'empreinte")
            Text(fingerprint)
                .font(Theme.mono(17))
                .textSelection(.enabled)
                .padding(16)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(Theme.surface, in: RoundedRectangle(cornerRadius: 12))
                .accessibilityIdentifier("enrol.fingerprint")
            Text(
                "Le poste affiche l'empreinte de votre clé de membre. Elle doit être identique, caractère par caractère. Sinon, n'allez pas plus loin : quelqu'un s'interpose."
            )
            .font(Theme.ui(16)).foregroundStyle(Theme.secondary)
            Button("Identique") { model.enrolConfirm() }
                .buttonStyle(PrimaryButtonStyle())
                .accessibilityIdentifier("enrol.same")
            Button("Différente : abandonner") {
                Task {
                    await model.enrolCancel()
                    dismiss()
                }
            }
            .buttonStyle(SecondaryButtonStyle())
        }
    }

    private var passwordStep: some View {
        VStack(alignment: .leading, spacing: 18) {
            step(4, "Mot de passe de cet iPhone")
            Text(
                "Il ouvre le coffre de cet iPhone seulement. Il peut différer de celui du poste ; il ne peut pas être récupéré."
            )
            .font(Theme.ui(16)).foregroundStyle(Theme.secondary)
            MasterField(label: "Mot de passe maître", text: $password, identifier: "enrol.password", creating: true)
            MasterField(label: "Confirmation", text: $confirmation, identifier: "enrol.confirmation", creating: true)
            Button {
                Task {
                    if await model.enrolFinish(password: password, confirmation: confirmation) {
                        password = ""
                        confirmation = ""
                        dismiss()
                    }
                }
            } label: {
                if model.busy { ProgressView().tint(Theme.primaryText) } else { Text("Créer le coffre et synchroniser") }
            }
            .buttonStyle(PrimaryButtonStyle())
            .disabled(model.busy || password.isEmpty)
            .accessibilityIdentifier("enrol.finish")
        }
    }
}

/// The server section of the settings: joined or not, the code of this iPhone, the last sync.
struct ServerSection: View {
    @Environment(AppModel.self) private var model
    @State private var code: String?

    var body: some View {
        Section {
            if model.status?.joined == true {
                LabeledContent("Compte", value: "Rattaché")
                if let code {
                    LabeledContent("Code de cet iPhone") { Text(code).font(Theme.mono(15)) }
                }
                if let at = model.syncedAt {
                    LabeledContent("Synchronisé", value: at.formatted(date: .omitted, time: .shortened))
                }
                Button("Synchroniser maintenant") { Task { await model.sync() } }
                    .disabled(model.busy)
            } else {
                Text("Ce coffre n'est rattaché à aucun serveur.").foregroundStyle(Theme.secondary)
            }
        } header: {
            Text("Serveur").font(Theme.ui(13)).textCase(nil)
        } footer: {
            if model.status?.joined == true {
                Text("Si cet iPhone est perdu, retrouvez-le par ce code dans la liste des appareils de votre poste, et révoquez-le.")
            }
        }
        .task { code = await model.deviceCode() }
    }
}
