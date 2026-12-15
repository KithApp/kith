import KithCore
import SwiftUI

struct Overlay: Identifiable {
    let id = UUID()
    let kind: Kind

    enum Kind {
        case menu(TextRow, Conversation)
        case selectText(String)
        case endPoll(MessageId, Conversation)
        case reason(Ask)
        case add(ComposerModel)
        case newPoll(ComposerModel, question: String = "", edited: (id: MessageId, poll: Poll)? = nil)
        case location(ComposerModel)
        case picker(PickerTarget)
        case leave(id: String, name: String, direct: Bool)
        case roomCard(address: String)
        case chatMenu(ChatModel)
        case reactions(Message)
        case readers([String])
        case copyEmoji([CopySource])
        case peek(name: String, PeekModel)
        case source(MessageId)
        case forward(MessageId)
        case confirm(
            title: String, accept: String, hint: String, danger: Bool = false,
            onAccept: () -> Void
        )
        case video(MediaRef, name: String)
        case room(RoomRow)
        case space(String)
        case category(id: String, name: String)
        case addMenu
        case notify(id: String, name: String, space: Bool)
        case moveTo(spaceId: String, id: String)
        case create(CreateTarget?)
        case delete(spaceId: String, id: String, name: String, category: Bool)
        case spaceProfile(id: String, name: String)
        case leaveSpace(id: String, name: String)
        case status
        case unlock
        case scanToLink
        case scanToLogIn
        case asked(AskedForm)
        case sound(userId: String, name: String)
        case viewer(CoreImage)
        case nickname(userId: String, name: String)
        case profile(userId: String, name: String, avatar: MediaRef?)
    }
}

enum Ask {
    case moderate(roomId: String, userId: String, name: String, moderation: Moderation)
    case delete(MessageId)
    case report(ReportTarget, name: String)
}

indirect enum Page: Equatable {
    case find
    case explore
    case inbox
    case invites
    case settings
    case roomSettings(id: String, back: Page? = nil)
    case invite(id: String, back: Page? = nil)
}
