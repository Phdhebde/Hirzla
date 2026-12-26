import SwiftUI

/// The open vault: the list of secrets, search, add, settings, lock.
struct VaultView: View {
    @Environment(AppModel.self) private var model
    @State private var adding = false
    @State private var settings = false
    @State private var creatingVault = false
    @State private var enrolling = false

    var body: some View {
        @Bindable var model = model
        NavigationStack {
            List {
                if let message = model.message {
                    MessageBanner(text: message).listRowSeparator(.hidden)
                }
                ForEach(model.entries) { entry in
                    NavigationLink(value: entry) { EntryRow(entry: entry) }
                        .accessibilityIdentifier("entry.\(entry.title)")
                }
            }
            .listStyle(.plain)
            .overlay {
                if model.entries.isEmpty && model.message == nil {
                    ContentUnavailableView(
                        model.query.isEmpty ? "Aucun secret" : "Aucun résultat",
                        systemImage: model.query.isEmpty ? "key" : "magnifyingglass",
                        description: Text(
                            model.query.isEmpty
                                ? "Ajoutez un premier identifiant avec le bouton +." : "Aucun secret ne correspond."))
                }
            }
            .searchable(text: $model.query, prompt: "Rechercher")
            .onChange(of: model.query) { Task { await model.search() } }
            .refreshable {
                await model.sync()
                await model.search()
            }
            .navigationTitle(model.status?.alias ?? "Coffre")
            .navigationBarTitleDisplayMode(.inline)
            .navigationDestination(for: SecretEntry.self) { SecretDetailView(entry: $0) }
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    Button {
                        Task { await model.lock() }
                    } label: {
                        Label("Verrouiller", systemImage: "lock")
                    }
                    .accessibilityIdentifier("vault.lock")
                }
                ToolbarItem(placement: .principal) {
                    VaultSwitcher(creating: $creatingVault, enrolling: $enrolling)
                }
                ToolbarItemGroup(placement: .topBarTrailing) {
                    Button { settings = true } label: { Label("Réglages", systemImage: "gearshape") }
                        .accessibilityIdentifier("vault.settings")
                    Button { adding = true } label: { Label("Ajouter", systemImage: "plus") }
                        .accessibilityIdentifier("vault.add")
                }
            }
            .sheet(isPresented: $adding) { LoginFormView(editing: nil) }
            .sheet(isPresented: $settings) { SettingsView() }
            .sheet(isPresented: $creatingVault) { NewVaultView() }
            .sheet(isPresented: $enrolling) { EnrolView() }
        }
    }
}

private struct EntryRow: View {
    let entry: SecretEntry

    var body: some View {
        HStack(spacing: 12) {
            Text(String(entry.title.prefix(1)).uppercased())
                .font(Theme.ui(17, .medium))
                .frame(width: 40, height: 40)
                .background(Theme.surface, in: Circle())
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                Text(entry.title).font(Theme.ui(17, .medium)).lineLimit(1)
                if let subtitle = entry.username ?? entry.hosts.first {
                    Text(subtitle).font(Theme.ui(15)).foregroundStyle(Theme.secondary).lineLimit(1)
                }
            }
            if entry.favorite {
                Spacer()
                Image(systemName: "star.fill").foregroundStyle(Theme.braise)
                    .accessibilityLabel("Favori")
            }
        }
        .padding(.vertical, 4)
    }
}

/// One secret: its fields, each revealed or copied on demand, and its TOTP code.
struct SecretDetailView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let entry: SecretEntry
    @State private var password: String?
    @State private var notes: String?
    @State private var totp: TotpCode?
    @State private var totpFetched = Date.distantPast
    @State private var editing = false
    @State private var confirmDelete = false
    @State private var addingTotp = false
    @State private var copied: String?

    var body: some View {
        List {
            if let message = model.message {
                MessageBanner(text: message).listRowSeparator(.hidden)
            }
            if let username = entry.username {
                FieldRow(label: "Identifiant", value: username, mono: false) {
                    copy(.username, label: "Identifiant")
                }
            }
            FieldRow(label: "Mot de passe", value: password ?? "••••••••••", mono: true) {
                copy(.password, label: "Mot de passe")
            } trailing: {
                Button(password == nil ? "Afficher" : "Masquer") {
                    Task {
                        password = password == nil ? await model.reveal(entry, .password) : nil
                    }
                }
                .buttonStyle(.borderless)
                .accessibilityIdentifier("detail.reveal")
            }
            if let totp {
                TimelineView(.periodic(from: .now, by: 1)) { context in
                    let left = max(totp.secondsLeft - Int(context.date.timeIntervalSince(totpFetched)), 0)
                    FieldRow(label: "Code TOTP · \(left) s", value: grouped(totp.code), mono: true) {
                        model.copyText(totp.code)
                        flash("Code TOTP")
                    }
                    .task(id: left == 0) { if left == 0 { await loadTotp() } }
                }
            } else {
                Button("Ajouter un code TOTP") { addingTotp = true }
                    .accessibilityIdentifier("detail.addTotp")
            }
            ForEach(entry.hosts, id: \.self) { host in
                SiteRow(host: host) {
                    Task { await model.openSite(entry, host: host) }
                } copy: {
                    model.copyText(host)
                    flash("Site")
                }
            }
            Section {
                if let notes {
                    Text(notes).font(Theme.ui(16)).textSelection(.enabled)
                } else {
                    Button("Afficher les notes") {
                        Task { notes = await model.reveal(entry, .notes) ?? "" }
                    }
                }
            } header: {
                Text("Notes").font(Theme.ui(13)).foregroundStyle(Theme.secondary).textCase(nil)
            }
            Section {
                Button("Mettre à la corbeille", role: .destructive) { confirmDelete = true }
                    .accessibilityIdentifier("detail.delete")
            }
        }
        .listStyle(.insetGrouped)
        .scrollContentBackground(.hidden)
        .navigationTitle(entry.title)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            Button("Modifier") { editing = true }.accessibilityIdentifier("detail.edit")
        }
        .overlay(alignment: .bottom) {
            if let copied {
                Text("\(copied) copié. Effacé dans \(model.status?.clipboardClearS ?? 30) s.")
                    .font(Theme.ui(15))
                    .padding(.horizontal, 16).padding(.vertical, 10)
                    .foregroundStyle(Theme.primaryText)
                    .background(Theme.primaryFill, in: Capsule())
                    .padding(.bottom, 24)
                    .accessibilityIdentifier("detail.copied")
            }
        }
        .sheet(isPresented: $editing) { LoginFormView(editing: entry) }
        .sheet(isPresented: $addingTotp) {
            TotpFormView(entry: entry) { Task { await loadTotp() } }
        }
        .confirmationDialog("Mettre « \(entry.title) » à la corbeille ?", isPresented: $confirmDelete,
            titleVisibility: .visible)
        {
            Button("Mettre à la corbeille", role: .destructive) {
                Task {
                    await model.delete(entry)
                    dismiss()
                }
            }
        }
        .task { await loadTotp() }
        .onDisappear {
            password = nil
            notes = nil
            totp = nil
        }
    }

    private func loadTotp() async {
        totp = await model.totp(entry)
        totpFetched = .now
    }

    private func copy(_ field: SecretField, label: String) {
        Task { if await model.copy(entry, field) { flash(label) } }
    }

    private func flash(_ label: String) {
        withAnimation(.easeOut(duration: 0.15)) { copied = label }
        Task {
            try? await Task.sleep(for: .seconds(2))
            withAnimation(.easeOut(duration: 0.2)) { copied = nil }
        }
    }

    private func grouped(_ code: String) -> String {
        let mid = code.index(code.startIndex, offsetBy: code.count / 2)
        return "\(code[..<mid]) \(code[mid...])"
    }
}

/// A site of the record: touching it opens the browser, « Copier » copies its name.
private struct SiteRow: View {
    let host: String
    let open: () -> Void
    let copy: () -> Void

    var body: some View {
        HStack {
            Button(action: open) {
                VStack(alignment: .leading, spacing: 4) {
                    Text("Site").font(Theme.ui(13)).foregroundStyle(Theme.secondary)
                    Text(host).font(Theme.ui(17)).foregroundStyle(Theme.link).underline().lineLimit(2)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityHint("Ouvre le site dans le navigateur")
            .accessibilityIdentifier("detail.site")
            Button("Copier", action: copy).buttonStyle(.borderless)
        }
    }
}

private struct FieldRow<Trailing: View>: View {
    let label: String
    let value: String
    let mono: Bool
    let copy: () -> Void
    @ViewBuilder var trailing: () -> Trailing

    init(
        label: String, value: String, mono: Bool, copy: @escaping () -> Void,
        @ViewBuilder trailing: @escaping () -> Trailing = { EmptyView() }
    ) {
        self.label = label
        self.value = value
        self.mono = mono
        self.copy = copy
        self.trailing = trailing
    }

    var body: some View {
        HStack {
            Button(action: copy) {
                VStack(alignment: .leading, spacing: 4) {
                    Text(label).font(Theme.ui(13)).foregroundStyle(Theme.secondary)
                    Text(value).font(mono ? Theme.mono(17) : Theme.ui(17))
                        .foregroundStyle(Theme.text).lineLimit(2)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .buttonStyle(.plain)
            .accessibilityHint("Toucher pour copier")
            trailing()
        }
    }
}
