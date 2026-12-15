import KithCore
import UserNotifications

private let messages = "messages"
private let answerAction = "answer"
private let readAction = "read"
private let incomingCall = "incoming-call"
private let roomKey = "room"
private let threadKey = "thread"
private let avatarSide = 128

struct NotificationPlace: Equatable {
    let roomId: String
    let threadId: String?

    var tag: String { [roomId, threadId].compactMap(\.self).joined(separator: " ") }
}

enum MessageNotifications {
    static func register() {
        let reply = UNTextInputNotificationAction(
            identifier: answerAction, title: "Reply", options: [],
            textInputButtonTitle: "Send", textInputPlaceholder: "Reply"
        )
        let read = UNNotificationAction(identifier: readAction, title: "Mark as read", options: [])
        let category = UNNotificationCategory(identifier: messages, actions: [reply, read], intentIdentifiers: [])
        UNUserNotificationCenter.current().setNotificationCategories([category])
    }

    static func post(
        direct: Bool, roomId: String, threadId: String?, senderName: String, roomName: String, body: String
    ) {
        let content = UNMutableNotificationContent()
        content.title = direct ? senderName : roomName
        if !direct { content.subtitle = senderName }
        content.body = body
        content.sound = .default
        content.threadIdentifier = NotificationPlace(roomId: roomId, threadId: threadId).tag
        content.categoryIdentifier = messages
        content.userInfo = [roomKey: roomId, threadKey: threadId ?? ""]
        let request = UNNotificationRequest(identifier: UUID().uuidString, content: content, trigger: nil)
        UNUserNotificationCenter.current().add(request)
    }

    static func ringing(_ call: IncomingCall?) {
        let center = UNUserNotificationCenter.current()
        guard let call, !call.silent else {
            center.removeDeliveredNotifications(withIdentifiers: [incomingCall])
            center.removePendingNotificationRequests(withIdentifiers: [incomingCall])
            return
        }
        let content = UNMutableNotificationContent()
        content.title = call.name
        content.body = callLabel(call)
        content.sound = .defaultRingtone
        content.interruptionLevel = .timeSensitive
        content.userInfo = [roomKey: call.roomId]
        center.add(UNNotificationRequest(identifier: incomingCall, content: content, trigger: nil))
    }

    static func clear(_ roomId: String) {
        let center = UNUserNotificationCenter.current()
        center.getDeliveredNotifications { found in
            let matching = found.filter { ($0.request.content.userInfo[roomKey] as? String) == roomId }
            center.removeDeliveredNotifications(withIdentifiers: matching.map(\.request.identifier))
        }
    }

    static func clearAll() { UNUserNotificationCenter.current().removeAllDeliveredNotifications() }

    static func place(_ response: UNNotificationResponse) -> NotificationPlace? {
        let info = response.notification.request.content.userInfo
        guard let roomId = info[roomKey] as? String else { return nil }
        let thread = info[threadKey] as? String
        return NotificationPlace(roomId: roomId, threadId: thread?.isEmpty == false ? thread : nil)
    }

    static func answered(_ response: UNNotificationResponse) -> String? {
        guard response.actionIdentifier == answerAction else { return nil }
        let body = (response as? UNTextInputNotificationResponse)?.userText
            .trimmingCharacters(in: .whitespacesAndNewlines)
        return body?.isEmpty == false ? body : nil
    }

    static func markedRead(_ response: UNNotificationResponse) -> Bool { response.actionIdentifier == readAction }
}
