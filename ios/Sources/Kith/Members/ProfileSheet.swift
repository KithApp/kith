import KithCore
import SwiftUI

private let maxListed = 4
private let minuteMs: UInt64 = 60_000
private let hourMs = 60 * minuteMs
private let dayMs = 24 * hourMs
private let labelWidth: CGFloat = 116

struct ProfileRow {
    let icon: Icon
    let label: String
    var danger = false
    var stays = false
    let onClick: () -> Void
}

struct ProfileSheet: View {
    let state: AppState
    let userId: String
    let name: String
    let avatar: MediaRef?
    let onClosed: () -> Void
    @State private var naming = false

    var body: some View {
        Sheet(
            title: naming ? "Nickname for \(name)" : nil,
            onBack: naming ? { naming = false } : nil,
            onClosed: onClosed
        ) { sheet in
            if naming {
                NicknameForm(state: state, userId: userId) { sheet.close() }
            } else {
                profile(sheet)
            }
        }
    }

    private func profile(_ sheet: SheetScope) -> some View {
        let people = state.people
        let card = people.card.flatMap { $0.userId == userId ? $0 : nil }
        let presence = people.presence[userId]
        return Group {
            VStack(alignment: .leading, spacing: Sizes.fieldPadding) {
                HStack(spacing: Sizes.padding) {
                    Avatar(
                        userId,
                        card.flatMap { $0.roomAvatar ?? $0.avatar } ?? avatar,
                        size: Sizes.avatarCard,
                        presence: presenceColor(presence?.presence),
                        around: Palette.surface
                    )
                    Identity(
                        userId: userId,
                        name: card?.name ?? name,
                        nickname: people.nicknames[userId],
                        pronouns: card?.pronouns,
                        presence: presence
                    )
                }
                if let status = presence?.status { KithText(status) }
                if let card { Details(state: state, card: card) }
            }
            .padding(.horizontal, Sizes.gap)
            Separator().padding(.vertical, Sizes.gap)
            ForEach(Array(profileRows().enumerated()), id: \.offset) { _, row in
                MenuRow(row.icon, row.label, danger: row.danger, opens: row.stays) {
                    if row.stays { row.onClick() } else { sheet.close(then: row.onClick) }
                }
            }
        }
    }

    private func profileRows() -> [ProfileRow] {
        let shownName = state.people.name(userId, name)
        let own = userId == state.people.userId
        let chat = state.chat
        var rows: [ProfileRow] = []
        if !own {
            rows.append(ProfileRow(icon: Icons.message, label: "Message") {
                state.client.changeMembership(change: .startDirect(value: userId))
            })
        }
        if let open = chat {
            rows.append(ProfileRow(icon: Icons.mention, label: "Mention") {
                let thread = open.side?.conversation
                if thread == nil { open.show(nil) }
                (thread ?? open.main).composer.mention(.user(userId: userId, name: name))
            })
        }
        rows.append(ProfileRow(icon: Icons.copy, label: "Copy user ID") { state.copy(userId) })
        if own { return rows }
        let nicknamed = state.people.nicknames[userId] != nil
        rows.append(
            ProfileRow(icon: Icons.accountEdit, label: nicknamed ? "Change nickname" : "Set nickname", stays: true) {
                naming = true
            }
        )
        let ignored = state.people.ignored.contains(userId)
        rows.append(
            ProfileRow(icon: ignored ? Icons.eye : Icons.eyeOff, label: ignored ? "Stop ignoring" : "Ignore") {
                state.client.setIgnored(userId: userId, ignored: !ignored)
            }
        )
        rows.append(ProfileRow(icon: Icons.shieldLock, label: "Verify") {
            state.client.security(command: .verifyUser(value: userId))
        })
        let member = chat?.members.find(userId)
        let moderate = { (moderation: Moderation) in
            guard let chat else { return }
            state.show(
                .reason(.moderate(roomId: chat.room.id, userId: userId, name: shownName, moderation: moderation))
            )
        }
        if member?.canKick == true {
            rows.append(ProfileRow(icon: Icons.accountRemove, label: "Remove from the room", danger: true) {
                moderate(.kick)
            })
        }
        if member?.canBan == true {
            rows.append(ProfileRow(icon: Icons.ban, label: "Ban", danger: true) { moderate(.ban) })
        }
        rows.append(ProfileRow(icon: Icons.flag, label: "Report", danger: true) {
            state.show(.reason(.report(.user(value: userId), name: shownName)))
        })
        return rows
    }
}

private struct Identity: View {
    let userId: String
    let name: String
    let nickname: String?
    let pronouns: String?
    let presence: PresenceInfo?

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Line(nickname ?? name, style: .title)
            if nickname != nil { Line(name, style: .label) }
            KithText(userId, style: .label, color: Palette.muted, lines: 2).textSelection(.enabled)
            if let pronouns { Line(pronouns, style: .label) }
            if let presence { KithText(presenceLabel(presence), style: .label) }
        }
    }
}

private struct Details: View {
    let state: AppState
    let card: UserCard

    var body: some View {
        if let roomName = card.roomName {
            Detail(label: state.rooms.view.space != nil ? "Space nickname" : "Room nickname", value: roomName)
        }
        if let zone = card.timeZone.flatMap(TimeZone.init(identifier:)) {
            Detail(
                label: "Local time",
                value: Clock(zone: zone, clock24h: state.preferences.now.clock24h).time(nowMs())
            )
        }
        if let level = card.powerLevel {
            Detail(label: "Role", value: card.customRole ?? roleName(level, nil))
        }
        if let since = card.memberSinceMs {
            Detail(label: "Member since", value: memberSince(since))
        }
        if let mutual = listed(card.mutualServers) { Detail(label: "Mutual spaces", value: mutual) }
        if let mutual = listed(card.mutualDirect) { Detail(label: "Mutual DMs", value: mutual) }
    }
}

private struct Detail: View {
    let label: String
    let value: String

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 0) {
            KithText(label, style: .label, color: Palette.muted).frame(width: labelWidth, alignment: .leading)
            KithText(value, style: .label, color: Palette.text)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .accessibilityElement(children: .combine)
    }
}

private func memberSince(_ ms: UInt64) -> String {
    let format = DateFormatter()
    format.locale = Locale(identifier: "en")
    format.dateFormat = "d MMMM yyyy"
    return format.string(from: Date(timeIntervalSince1970: Double(ms) / 1000))
}

func listed(_ names: [String]) -> String? {
    guard !names.isEmpty else { return nil }
    let more = names.count - maxListed
    return names.prefix(maxListed).joined(separator: ", ") + (more > 0 ? " and \(more) more" : "")
}

func presenceLabel(_ info: PresenceInfo, nowMs now: UInt64 = nowMs()) -> String {
    switch info.presence {
    case .online: "Online"
    case .idle: "Idle"
    case .doNotDisturb: "Do not disturb"
    case .offline: info.lastActiveMs.map { "Offline, last active \(ago($0, now))" } ?? "Offline"
    }
}

func ago(_ thenMs: UInt64, _ nowMs: UInt64) -> String {
    let elapsed = nowMs > thenMs ? nowMs - thenMs : 0
    let (count, unit): (UInt64, String) =
        elapsed < minuteMs ? (0, "")
        : elapsed < hourMs ? (elapsed / minuteMs, "minute")
        : elapsed < dayMs ? (elapsed / hourMs, "hour")
        : (elapsed / dayMs, "day")
    if unit.isEmpty { return "just now" }
    return "\(count) \(unit)\(count == 1 ? "" : "s") ago"
}

private struct NicknameForm: View {
    let state: AppState
    let userId: String
    let onDone: () -> Void
    @State private var input: String

    init(state: AppState, userId: String, onDone: @escaping () -> Void) {
        self.state = state
        self.userId = userId
        self.onDone = onDone
        _input = State(initialValue: state.people.nicknames[userId] ?? "")
    }

    var body: some View {
        SheetForm(
            "Save",
            hint: "Only you see this nickname. It shows instead of their name everywhere and syncs to your other devices.",
            onAccept: save
        ) {
            Field(text: $input, "Nickname", focused: true, onDone: save)
            if state.people.nicknames[userId] != nil {
                MenuRow(Icons.delete, "Remove nickname", danger: true) {
                    state.client.setNickname(userId: userId, nickname: nil)
                    onDone()
                }
            }
        }
    }

    private func save() {
        state.client.setNickname(userId: userId, nickname: input.trimmed.isEmpty ? nil : input.trimmed)
        onDone()
    }
}
