import SwiftUI

/// What the application shows, phase by phase.
struct RootView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        Group {
            switch model.phase {
            case .starting:
                ProgressView("Démarrage du noyau…")
                    .font(Theme.ui(17))
            case .failed(let text):
                FailedView(text: text)
            case .absent:
                CreateVaultView()
            case .locked:
                UnlockView()
            case .unlocked:
                VaultView()
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Theme.background)
        .foregroundStyle(Theme.text)
        .tint(Theme.link)
    }
}

private struct FailedView: View {
    let text: String

    var body: some View {
        VStack(spacing: 16) {
            LogoMark(size: 56)
            Text("Hirzla ne peut pas démarrer").font(Theme.ui(22, .medium))
            Text(text).font(Theme.ui(16)).foregroundStyle(Theme.secondary)
                .multilineTextAlignment(.center)
        }
        .padding(32)
    }
}

/// The master password field: never autocorrected, never stored by the system.
struct MasterField: View {
    let label: String
    @Binding var text: String
    var identifier: String
    /// A new master password: no content type, so that the system's password AutoFill neither
    /// offers a strong password nor takes the field over.
    var creating = false

    var body: some View {
        SecureField(label, text: $text)
            .textContentType(creating ? nil : .password)
            .textInputAutocapitalization(.never)
            .autocorrectionDisabled()
            .font(Theme.mono(17))
            .padding(14)
            .background(Theme.surface, in: RoundedRectangle(cornerRadius: 12))
            .accessibilityIdentifier(identifier)
    }
}

/// First launch: the master password, typed twice.
struct CreateVaultView: View {
    @Environment(AppModel.self) private var model
    @State private var password = ""
    @State private var confirmation = ""
    @State private var enrolling = false

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                LogoMark(size: 64).padding(.top, 48)
                Text("Créer le coffre").font(Theme.ui(28, .medium, relativeTo: .largeTitle))
                Text(
                    "Le coffre est chiffré sur cet iPhone par votre mot de passe maître. Hirzla ne peut pas le retrouver : choisissez-en un d'au moins 12 caractères et gardez-le."
                )
                .font(Theme.ui(16)).foregroundStyle(Theme.secondary)
                MasterField(label: "Mot de passe maître", text: $password, identifier: "create.password", creating: true)
                MasterField(label: "Confirmation", text: $confirmation, identifier: "create.confirmation", creating: true)
                if let message = model.message { MessageBanner(text: message) }
                Button {
                    Task {
                        if await model.create(password: password, confirmation: confirmation) {
                            password = ""
                            confirmation = ""
                        }
                    }
                } label: {
                    if model.busy { ProgressView().tint(Theme.primaryText) } else { Text("Créer le coffre") }
                }
                .buttonStyle(PrimaryButtonStyle())
                .disabled(model.busy || password.isEmpty)
                .accessibilityIdentifier("create.submit")
                Button("Rejoindre mon compte") { enrolling = true }
                    .buttonStyle(SecondaryButtonStyle())
                    .accessibilityIdentifier("create.join")
                Text("Votre organisation utilise un serveur Hirzla : rejoignez votre compte avec le lien d'invitation.")
                    .font(Theme.ui(14)).foregroundStyle(Theme.secondary)
            }
            .padding(24)
        }
        .sheet(isPresented: $enrolling) { EnrolView() }
    }
}

/// The vault is locked: master password, or Face ID / Touch ID when enrolled.
struct UnlockView: View {
    @Environment(AppModel.self) private var model
    @State private var password = ""
    @State private var creatingVault = false
    @State private var enrolling = false
    @FocusState private var focused: Bool

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                HStack {
                    LogoMark(size: 64)
                    Spacer()
                    if model.vaults.count > 1 {
                        VaultSwitcher(creating: $creatingVault, enrolling: $enrolling)
                    }
                }
                .padding(.top, 48)
                HStack(spacing: 8) {
                    Rectangle().fill(Theme.text).frame(width: 10, height: 10)
                        .accessibilityHidden(true)
                    Text("Le coffre est verrouillé.").font(Theme.ui(28, .medium, relativeTo: .largeTitle))
                }
                if model.vaults.count > 1, let alias = model.status?.alias {
                    Text(alias).font(Theme.ui(17)).foregroundStyle(Theme.secondary)
                        .accessibilityIdentifier("unlock.alias")
                }
                MasterField(label: "Mot de passe maître", text: $password, identifier: "unlock.password")
                    .focused($focused)
                    .onSubmit { submit() }
                if let message = model.message { MessageBanner(text: message) }
                Button(action: submit) {
                    if model.busy { ProgressView().tint(Theme.primaryText) } else { Text("Ouvrir") }
                }
                .buttonStyle(PrimaryButtonStyle())
                .disabled(model.busy || password.isEmpty)
                .accessibilityIdentifier("unlock.submit")
                if model.canUnlockWithBiometrics, let name = model.biometryName {
                    Button {
                        Task { await model.unlockWithBiometrics() }
                    } label: {
                        Label("Ouvrir avec \(name)", systemImage: name == "Touch ID" ? "touchid" : "faceid")
                    }
                    .buttonStyle(SecondaryButtonStyle())
                    .disabled(model.busy)
                    .accessibilityIdentifier("unlock.biometrics")
                }
            }
            .padding(24)
        }
        .task(id: model.status?.alias) {
            if model.canUnlockWithBiometrics { await model.unlockWithBiometrics() } else { focused = true }
        }
        .sheet(isPresented: $creatingVault) { NewVaultView() }
        .sheet(isPresented: $enrolling) { EnrolView() }
        .onDisappear { password = "" }
    }

    private func submit() {
        guard !password.isEmpty else { return }
        Task {
            await model.unlock(password: password)
            // Cleared whatever the outcome: the field holds the password no longer than needed.
            password = ""
        }
    }
}

/// Shown over the application whenever it is not active, so that the app switcher's snapshot
/// shows no secret (ADR 0090 § 6).
struct PrivacyCover: View {
    var body: some View {
        ZStack {
            Theme.background.ignoresSafeArea()
            LogoMark(size: 72)
        }
        .accessibilityIdentifier("privacy.cover")
    }
}
