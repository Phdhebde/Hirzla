import SwiftUI

/// A new login, or the change of one.
struct LoginFormView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let editing: SecretEntry?
    @State private var draft = LoginDraft()
    @State private var loaded = false

    var body: some View {
        NavigationStack {
            Form {
                if let message = model.message {
                    MessageBanner(text: message).listRowBackground(Color.clear)
                }
                Section {
                    TextField("Titre", text: $draft.title)
                        .accessibilityIdentifier("form.title")
                    TextField("Identifiant", text: $draft.username)
                        .textContentType(.username)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .accessibilityIdentifier("form.username")
                    HStack {
                        SecureField("Mot de passe", text: $draft.password)
                            .font(Theme.mono(17))
                            .textInputAutocapitalization(.never)
                            .autocorrectionDisabled()
                            .accessibilityIdentifier("form.password")
                        Button {
                            Task { if let p = await model.generate() { draft.password = p } }
                        } label: {
                            Image(systemName: "dice")
                        }
                        .accessibilityLabel("Générer un mot de passe")
                        .accessibilityIdentifier("form.generate")
                    }
                    TextField("Adresse du site", text: $draft.url)
                        .keyboardType(.URL)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .accessibilityIdentifier("form.url")
                }
                Section("Notes") {
                    TextField("Notes", text: $draft.notes, axis: .vertical)
                        .lineLimit(3...8)
                        .accessibilityIdentifier("form.notes")
                }
            }
            .navigationTitle(editing == nil ? "Nouvel identifiant" : "Modifier")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Annuler") { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Enregistrer") {
                        Task {
                            if await model.save(draft, editing: editing) {
                                draft = LoginDraft()
                                dismiss()
                            }
                        }
                    }
                    .disabled(model.busy || draft.title.trimmingCharacters(in: .whitespaces).isEmpty)
                    .accessibilityIdentifier("form.save")
                }
            }
            .task { await load() }
        }
        .onDisappear { draft = LoginDraft() }
    }

    /// When editing, the current values: the password and notes are read from the core.
    private func load() async {
        guard let editing, !loaded else { return }
        loaded = true
        draft.title = editing.title
        draft.username = editing.username ?? ""
        draft.url = editing.hosts.first.map { "https://\($0)" } ?? ""
        draft.password = await model.reveal(editing, .password) ?? ""
        draft.notes = await model.reveal(editing, .notes) ?? ""
        model.message = nil
    }
}

/// Adds the TOTP of a secret: the `otpauth://` address or the base32 key.
struct TotpFormView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let entry: SecretEntry
    let added: () -> Void
    @State private var input = ""

    var body: some View {
        NavigationStack {
            Form {
                if let message = model.message {
                    MessageBanner(text: message).listRowBackground(Color.clear)
                }
                SecureField("otpauth://… ou clé base32", text: $input)
                    .font(Theme.mono(15))
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .accessibilityIdentifier("totp.input")
            }
            .navigationTitle("Code TOTP")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Annuler") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Ajouter") {
                        Task {
                            if await model.setTotp(entry, input: input) {
                                input = ""
                                added()
                                dismiss()
                            }
                        }
                    }
                    .disabled(input.isEmpty || model.busy)
                    .accessibilityIdentifier("totp.save")
                }
            }
        }
    }
}

/// Face ID / Touch ID, the delays of the vault, and what this application is.
struct SettingsView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var enrolling = false
    @State private var password = ""

    var body: some View {
        NavigationStack {
            Form {
                if let message = model.message {
                    MessageBanner(text: message).listRowBackground(Color.clear)
                }
                Section {
                    if let name = model.biometryName {
                        if model.status?.biometrics == true {
                            LabeledContent(name, value: "Activé")
                            Button("Désactiver \(name)", role: .destructive) {
                                Task { await model.removeBiometrics() }
                            }
                        } else if enrolling {
                            MasterField(label: "Mot de passe maître", text: $password,
                                identifier: "settings.password")
                            Button("Activer \(name)") {
                                Task {
                                    if await model.enrolBiometrics(password: password) {
                                        enrolling = false
                                    }
                                    password = ""
                                }
                            }
                            .disabled(password.isEmpty || model.busy)
                        } else {
                            Button("Activer \(name)") { enrolling = true }
                                .accessibilityIdentifier("settings.enrol")
                        }
                    } else {
                        Text("Aucun Face ID ni Touch ID n'est configuré sur cet iPhone.")
                            .foregroundStyle(Theme.secondary)
                    }
                } header: {
                    Text("Déverrouillage").font(Theme.ui(13)).textCase(nil)
                } footer: {
                    Text(
                        "Le mot de passe maître reste toujours valable. Face ID ou Touch ID ouvre le coffre sur cet iPhone seulement ; un changement de la biométrie de l'appareil le désactive."
                    )
                }
                Section {
                    LabeledContent("Verrouillage automatique", value: "\(model.status?.autoLockS ?? 0) s")
                    LabeledContent("Effacement du presse-papiers", value: "\(model.status?.clipboardClearS ?? 0) s")
                } header: {
                    Text("Coffre").font(Theme.ui(13)).textCase(nil)
                }
                Section {
                    LabeledContent("Version", value: Bundle.main.version)
                    Text(
                        "L'application iOS est hors de la configuration évaluée : le noyau y tourne dans le processus de l'application (ADR 0090)."
                    )
                    .font(Theme.ui(14)).foregroundStyle(Theme.secondary)
                } header: {
                    Text("À propos").font(Theme.ui(13)).textCase(nil)
                }
            }
            .navigationTitle("Réglages")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { Button("Fermer") { dismiss() } }
        }
        .onDisappear { password = "" }
    }
}

extension Bundle {
    var version: String {
        (object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String) ?? "?"
    }
}
