import KithCore
import SwiftUI

private let mappedPrefix = "::ffff:"

func shownAddress(_ ip: String?) -> String? {
    guard let ip else { return nil }
    return ip.hasPrefix(mappedPrefix) ? String(ip.dropFirst(mappedPrefix.count)) : ip
}

struct SessionsPage: View {
    let state: AppState
    let back: () -> Void

    var body: some View {
        let model = state.settings
        SettingsPage(
            "Sessions",
            hint: "The devices and apps where you are signed in. Sign out the ones you don't know.",
            onBack: back
        ) {
            if model.qrOffered {
                SettingsGroup("Another device") {
                    Note("Log in a new device with Kith or Element X. It is logged in and verified in one go.")
                    HStack(spacing: Sizes.gap) {
                        KithButton("Show a code") { state.client.qrLogin(command: .showCode) }
                        KithButton("Scan its code") { state.show(.scanToLink) }
                    }
                    .padding(Sizes.fieldPadding)
                }
            }
            SettingsGroup("Signed in") {
                if let devices = model.devices {
                    if devices.isEmpty {
                        Note("No sessions found.")
                    }
                    ForEach(devices.filter(\.current) + devices.filter { !$0.current }, id: \.id) {
                        Session(state: state, device: $0)
                    }
                } else {
                    Note("Loading your sessions")
                }
            }
        }
    }
}

private struct Session: View {
    let state: AppState
    let device: Device
    @State private var open = false

    var body: some View {
        let seen = device.lastSeenMs.map { "last seen " + ago($0, nowMs()) } ?? "never seen online"
        let address = shownAddress(device.lastSeenIp).map { " from \($0)" } ?? ""
        ListRow(
            device.current ? "\(device.name) (this device)" : device.name,
            detail: "\(seen)\(address), \(device.id)",
            onClick: { open.toggle() },
            leading: {
            Glyph(
                device.verified ? Icons.shieldCheck : Icons.shieldAlert,
                color: device.verified ? Palette.textSecondary : Palette.error,
                label: device.verified ? "Verified" : "Not verified"
            )
            }
        )
        if open { actions }
    }

    private var actions: some View {
        HStack(spacing: Sizes.gap) {
            KithButton("Rename", kind: .quiet) {
                state.show(
                    .asked(
                        AskedForm(
                            title: "Rename this session",
                            hint: "People you talk to can see session names, so leave private details out.",
                            accept: "Rename",
                            inputs: [FormInput(label: "Session name", given: device.name)]
                        ) { values, _ in
                            state.client.security(
                                command: .renameDevice(deviceId: device.id, name: values[0])
                            )
                            state.client.security(command: .loadDevices)
                        }
                    )
                )
            }
            if !device.current {
                if !device.verified {
                    KithButton("Verify") {
                        state.client.security(command: .verifyOwnDevice(value: device.id))
                    }
                }
                KithButton("Sign out", kind: .danger) {
                    state.show(
                        .confirm(
                            title: "Sign out \(device.name)?",
                            accept: "Sign out",
                            hint: "That device needs to log in again to see your messages.",
                            danger: true,
                            onAccept: {
                                state.client.security(
                                    command: .signOut(deviceId: device.id, password: nil)
                                )
                            }
                        )
                    )
                }
            }
        }
        .padding(.horizontal, Sizes.fieldPadding)
    }
}

func nowMs() -> UInt64 { UInt64(max(Date().timeIntervalSince1970 * 1000, 0)) }
