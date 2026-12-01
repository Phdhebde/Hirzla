import SwiftUI

@main
struct HirzlaApp: App {
    @State private var model = AppModel()
    @Environment(\.scenePhase) private var scenePhase

    var body: some Scene {
        WindowGroup {
            RootView()
                .environment(model)
                .overlay { if scenePhase != .active { PrivacyCover() } }
                .task { await launch() }
                .onChange(of: scenePhase) { _, phase in
                    switch phase {
                    case .background: model.didEnterBackground()
                    case .active: Task { await model.didBecomeActive() }
                    default: break
                    }
                }
        }
    }

    private func launch() async {
        guard model.phase == .starting else { return }
        let environment = ProcessInfo.processInfo
        #if DEBUG
            // Unit tests drive the core themselves, in a directory of their own.
            if environment.environment["XCTestConfigurationFilePath"] != nil
                && !environment.arguments.contains("-hirzla-ui-test")
            {
                return
            }
        #endif
        do {
            #if DEBUG
                // Interface tests: a fresh vault for each launch, never the real one.
                let directory =
                    environment.arguments.contains("-hirzla-ui-test")
                    ? try DataDirectory.temporary() : try DataDirectory.standard()
            #else
                let directory = try DataDirectory.standard()
            #endif
            await model.start(directory: directory)
        } catch {
            await model.start(directory: URL(fileURLWithPath: "/nonexistent"))
        }
    }
}
