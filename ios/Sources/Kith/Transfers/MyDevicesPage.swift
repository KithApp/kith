import KithCore
import SwiftUI

let myDevices = "My devices"

struct MyDevicesPage: View {
    let state: AppState
    let onBack: () -> Void
    @State private var picking = false

    var body: some View {
        let own = state.people.userId
        let transfers = state.transfers.with(own)
        VStack(spacing: 0) {
            Header(myDevices, back: onBack)
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 0) {
                    if transfers.isEmpty { Note("Files you send here go straight to your other device.") }
                    ForEach(transfers, id: \.id) { TransferRow(state: state, transfer: $0) }
                }
                .padding(.vertical, Sizes.gap)
            }
            .defaultScrollAnchor(.bottom)
            .frame(maxHeight: .infinity)
            KithButton("Send a file", icon: Icons.file, wide: true) { picking = true }
                .sendsDirectly($picking, state.transfers, to: own)
                .padding(.horizontal, Sizes.gap)
                .padding(.bottom, Sizes.gap)
        }
        .background(Palette.background.ignoresSafeArea())
        .onAppear { state.transfersSeen(own) }
    }
}
