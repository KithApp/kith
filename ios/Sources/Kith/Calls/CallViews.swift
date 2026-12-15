import AVFoundation
import KithCore
import SwiftUI

private let stripHeight: CGFloat = 112
private let stripShape: CGFloat = 3 / 4

struct CallStatus: View {
    let model: CallModel

    var body: some View {
        TimelineView(.periodic(from: .now, by: 1)) { context in
            Line(text(context.date), style: .label, color: Palette.live)
        }
    }

    private func text(_ now: Date) -> String {
        switch model.state?.connection {
        case .connecting: "Connecting"
        case .reconnecting: "Reconnecting"
        default: model.startedAt.map { callLength(Int(now.timeIntervalSince($0))) } ?? "Connected"
        }
    }
}

struct CallBar: View {
    let state: AppState

    var body: some View {
        let model = state.call
        if let call = model.state {
            HStack(spacing: Sizes.gap) {
                Glyph(Icons.volume, color: Palette.live)
                Line(state.placeName(call.roomId))
                CallStatus(model: model).frame(maxWidth: .infinity, alignment: .leading)
                IconButton(call.muted ? Icons.microphoneOff : Icons.microphone, call.muted ? "Unmute" : "Mute", color: call.muted ? Palette.error : Palette.text) {
                    model.toggleMute()
                }
                IconButton(Icons.hangUp, "Disconnect", color: Palette.error) { state.client.leaveCall() }
            }
            .padding(.leading, Sizes.padding)
            .padding(.trailing, Sizes.gap / 2)
            .background(Palette.field.ignoresSafeArea(edges: .top))
            .contentShape(Rectangle())
            .onTapGesture { model.show(true) }
            .accessibilityAction(named: "Open the call") { model.show(true) }
        }
    }
}

struct CallScreen: View {
    let state: AppState

    var body: some View {
        let model = state.call
        if let call = model.state, let device = state.device?.calls {
            VStack(spacing: 0) {
                Header(
                    state.placeName(call.roomId),
                    back: { model.show(false) },
                    backIcon: Icons.chevronDown,
                    backLabel: "Make the call small",
                    actions: {
                        if call.camera { IconButton(Icons.replay, "Switch the camera") { device.flipCamera() } }
                        IconButton(Icons.message, "Open the chat") {
                            model.show(false)
                            state.page = nil
                            state.openRoom(call.roomId)
                        }
                    }
                )
                .overlay(alignment: .bottomLeading) {
                    CallStatus(model: model).padding(.leading, Sizes.row + Sizes.gap * 1.5).padding(.bottom, Sizes.gap / 2)
                }
                CallTiles(call: call, model: model, front: device.front) { state.show(.sound(userId: $0.userId, name: $0.name)) }
                    .frame(maxHeight: .infinity)
                CallControls(state: state, call: call, device: device)
            }
            .background(Palette.background.ignoresSafeArea())
            .accessibilityAction(.escape) { if model.focused != nil { model.focused = nil } else { model.show(false) } }
        }
    }
}

private struct CallTiles: View {
    let call: CallState
    let model: CallModel
    let front: Bool
    let onSound: (Tile) -> Void
    @State private var size = CGSize(width: 1, height: 1)

    var body: some View {
        let all = tiles(call)
        let mirrored = { (tile: Tile) in tile.own && !tile.screen && front }
        Group {
            if let main = all.first(where: { $0.key == model.focused }) {
                VStack(spacing: Sizes.gap) {
                    CallTile(tile: main, mirrored: mirrored(main), onSound: { onSound(main) }) { model.focused = nil }
                    if all.count > 1 {
                        ScrollView(.horizontal) {
                            HStack(spacing: Sizes.gap) {
                                ForEach(all.filter { $0 != main }) { tile in
                                    CallTile(tile: tile, mirrored: mirrored(tile), onSound: { onSound(tile) }) { model.focused = tile.key }
                                        .frame(width: stripHeight * stripShape, height: stripHeight)
                                }
                            }
                        }
                        .frame(height: stripHeight)
                    }
                }
            } else {
                let grid = gridFor(all.count, width: size.width, height: size.height)
                VStack(spacing: Sizes.gap) {
                    ForEach(Array(stride(from: 0, to: all.count, by: max(grid.columns, 1))), id: \.self) { start in
                        HStack(spacing: Sizes.gap) {
                            ForEach(all[start..<min(start + grid.columns, all.count)]) { tile in
                                CallTile(tile: tile, mirrored: mirrored(tile), onSound: { onSound(tile) }) { model.focused = tile.key }
                            }
                        }
                    }
                }
            }
        }
        .padding(Sizes.gap)
        .onGeometryChange(for: CGSize.self) { $0.size } action: { size = $0 }
    }
}

struct CallControls: View {
    let state: AppState
    let call: CallState
    let device: CallDevice
    @State private var choosing = false

    var body: some View {
        let model = state.call
        let colored = { (on: Bool) in on ? Palette.text : Palette.error }
        HStack {
            Spacer()
            IconButton(call.muted ? Icons.microphoneOff : Icons.microphone, call.muted ? "Unmute" : "Mute", color: colored(!call.muted)) {
                if AVAudioApplication.shared.recordPermission != .granted {
                    withMicrophone(state) { device.microphoneAllowed() }
                }
                model.toggleMute()
            }
            Spacer()
            IconButton(call.deafened ? Icons.headphonesOff : Icons.headphones, call.deafened ? "Undeafen" : "Deafen", color: colored(!call.deafened)) {
                model.toggleDeafen()
            }
            Spacer()
            IconButton(call.camera ? Icons.video : Icons.videoOff, call.camera ? "Turn off camera" : "Turn on camera", color: Palette.text, selected: call.camera) {
                if call.camera { state.client.setCamera(on: false) } else { askCamera() }
            }
            Spacer()
            IconButton(routeIcon(device.routes.chosen), "Sound output", color: Palette.text) { choosing = true }
            Spacer()
            IconButton(Icons.hangUp, "Disconnect", color: Palette.error) { state.client.leaveCall() }
            Spacer()
        }
        .padding(.vertical, Sizes.gap)
        .overlay {
            if choosing {
                Sheet(title: "Sound output", onClosed: { choosing = false }) { sheet in
                    ForEach(device.routes.routes) { route in
                        RadioRow(route.name, selected: route.kind == device.routes.chosen) {
                            sheet.close { device.routes.choose(route) }
                        }
                    }
                }
            }
        }
    }

    private func askCamera() {
        let allowed = {
            state.client.setCamera(on: true)
        }
        switch AVCaptureDevice.authorizationStatus(for: .video) {
        case .authorized: allowed()
        case .notDetermined:
            AVCaptureDevice.requestAccess(for: .video) { granted in
                Task { @MainActor in
                    if granted { allowed() } else { refused() }
                }
            }
        default: refused()
        }
    }

    private func refused() {
        state.toasts.error("Kith may not use the camera. You can allow it in the settings of your phone.")
    }

    private func routeIcon(_ kind: RouteKind?) -> Icon {
        switch kind {
        case .bluetooth, .wired: Icons.headphones
        case .earpiece: Icons.phone
        case .speaker, nil: Icons.volume
        }
    }
}
