import SwiftUI
import UIKit

/// The colours and type of `brand/README.md`: flat surfaces, pill buttons, Braise for states
/// and the logo only, Space Grotesk for the interface, JetBrains Mono for values one copies.
enum Theme {
    private static func rgb(_ hex: UInt32) -> UIColor {
        UIColor(
            red: CGFloat((hex >> 16) & 0xFF) / 255, green: CGFloat((hex >> 8) & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255, alpha: 1)
    }

    private static func dynamic(light: UInt32, dark: UInt32) -> Color {
        Color(UIColor { $0.userInterfaceStyle == .dark ? rgb(dark) : rgb(light) })
    }

    static let fonte: UInt32 = 0x1B2023
    static let givre: UInt32 = 0xF5F7F8

    /// Page background: white, Fonte in dark mode.
    static let background = dynamic(light: 0xFFFFFF, dark: fonte)
    /// Filled greys: search fields, icon discs, cards.
    static let surface = dynamic(light: givre, dark: 0x30373C)
    static let text = dynamic(light: fonte, dark: givre)
    static let secondary = dynamic(light: 0x5C6870, dark: 0xA9B4BA)
    static let line = dynamic(light: 0xDDE3E6, dark: 0x30373C)
    /// Braise: the logo, the open state, links (dark Braise on a light background).
    static let braise = Color(rgb(0xEF753C))
    static let link = dynamic(light: 0xB8501C, dark: 0xEF753C)
    /// Main action: Fonte pill with Givre text, inverted in dark mode.
    static let primaryFill = dynamic(light: fonte, dark: givre)
    static let primaryText = dynamic(light: givre, dark: fonte)
    static let alertText = dynamic(light: 0x9B2520, dark: 0xFBE4E2)
    static let alertFill = dynamic(light: 0xFBE4E2, dark: 0x5A1A17)

    static func ui(_ size: CGFloat, _ weight: Font.Weight = .regular, relativeTo style: Font.TextStyle = .body)
        -> Font
    {
        .custom("Space Grotesk", size: size, relativeTo: style).weight(weight)
    }

    static func mono(_ size: CGFloat = 17, relativeTo style: Font.TextStyle = .body) -> Font {
        .custom("JetBrains Mono", size: size, relativeTo: style)
    }
}

/// The main action of a zone: a Fonte pill, one per zone.
struct PrimaryButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(Theme.ui(17, .medium))
            .frame(maxWidth: .infinity, minHeight: 50)
            .foregroundStyle(Theme.primaryText)
            .background(Theme.primaryFill, in: Capsule())
            .opacity(enabled ? (configuration.isPressed ? 0.8 : 1) : 0.4)
    }
}

/// Other actions: an outlined pill.
struct SecondaryButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(Theme.ui(17, .medium))
            .frame(maxWidth: .infinity, minHeight: 50)
            .foregroundStyle(Theme.text)
            .overlay(Capsule().stroke(Theme.text, lineWidth: 1))
            .opacity(configuration.isPressed ? 0.6 : 1)
    }
}

/// The symbol « les couches »: two hexagonal rings with offset openings around an ember core.
struct LogoMark: View {
    var size: CGFloat = 72

    var body: some View {
        Canvas { context, canvas in
            let s = canvas.width / 64
            func hexagon(radius: CGFloat) -> Path {
                var p = Path()
                for k in 0..<6 {
                    let a = (CGFloat(k) * 60 - 90) * .pi / 180
                    let point = CGPoint(x: 32 * s + radius * s * cos(a), y: 32 * s + radius * s * sin(a))
                    k == 0 ? p.move(to: point) : p.addLine(to: point)
                }
                p.closeSubpath()
                return p
            }
            // Openings offset: right side for the outer ring, left side for the inner one.
            let ring = StrokeStyle(lineWidth: 5 * s, lineJoin: .miter)
            context.stroke(
                hexagon(radius: 27).trimmedPath(from: 0, to: 0.22), with: .color(Theme.text), style: ring)
            context.stroke(
                hexagon(radius: 27).trimmedPath(from: 0.28, to: 1), with: .color(Theme.text), style: ring)
            context.stroke(
                hexagon(radius: 17).trimmedPath(from: 0, to: 0.72), with: .color(Theme.secondary), style: ring)
            context.stroke(
                hexagon(radius: 17).trimmedPath(from: 0.78, to: 1), with: .color(Theme.secondary), style: ring)
            context.fill(hexagon(radius: 8), with: .color(Theme.braise))
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}

/// A refusal shown above a screen.
struct MessageBanner: View {
    let text: String

    var body: some View {
        Label {
            Text(text).font(Theme.ui(15))
        } icon: {
            Image(systemName: "exclamationmark.triangle.fill")
        }
        .foregroundStyle(Theme.alertText)
        .padding(12)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Theme.alertFill, in: RoundedRectangle(cornerRadius: 12))
        .accessibilityIdentifier("message")
    }
}
