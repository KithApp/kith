import SwiftUI

private let toastWidth: CGFloat = 480

struct Toast: Equatable {
    let id: Int
    let text: String
    let error: Bool
}

@MainActor @Observable
final class Toasts {
    private static let lifetime = Duration.seconds(5)
    private(set) var shown: Toast?
    private var next = 0
    private var closing: Task<Void, Never>?

    func info(_ text: String) { show(text, error: false) }

    func error(_ text: String) { show(text, error: true) }

    func close() {
        closing?.cancel()
        shown = nil
    }

    private func show(_ text: String, error: Bool) {
        next += 1
        shown = Toast(id: next, text: text, error: error)
        UIAccessibility.post(notification: .announcement, argument: text)
        closing?.cancel()
        closing = Task {
            try? await Task.sleep(for: Self.lifetime)
            if !Task.isCancelled { shown = nil }
        }
    }
}

struct ToastHost: View {
    let toasts: Toasts

    var body: some View {
        ZStack {
            if let toast = toasts.shown {
                card(toast).transition(.opacity)
            }
        }
        .animation(.easeOut(duration: 0.15), value: toasts.shown)
    }

    private func card(_ toast: Toast) -> some View {
        HStack(alignment: .top, spacing: Sizes.fieldPadding) {
            Glyph(
                toast.error ? Icons.alert : Icons.check,
                color: toast.error ? Palette.error : Palette.textSecondary
            )
            KithText(toast.text, style: .label, color: Palette.text)
        }
        .padding(Sizes.fieldPadding)
        .background(Palette.surface, in: Shapes.panel)
        .overlay { Shapes.panel.strokeBorder(Palette.popoverLine, lineWidth: Sizes.line) }
        .frame(maxWidth: toastWidth)
        .padding(Sizes.padding)
        .onTapGesture { toasts.close() }
        .accessibilityAction(named: "Dismiss") { toasts.close() }
    }
}
