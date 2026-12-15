import SwiftUI

enum Sizes {
    static let line: CGFloat = 1
    static let gap: CGFloat = 8
    static let padding: CGFloat = 16
    static let row: CGFloat = 48
    static let fieldPadding: CGFloat = 12
    static let header: CGFloat = 56
    static let rail: CGFloat = 64
    static let avatarTimeline: CGFloat = 36
    static let avatarList: CGFloat = 28
    static let avatarSmall: CGFloat = 20
    static let avatarRail: CGFloat = 44
    static let avatarCard: CGFloat = 72
    static let icon: CGFloat = 22
    static let pageWidth: CGFloat = 600
    static let sidePane: CGFloat = 360
}

enum Shapes {
    static let small = RoundedRectangle(cornerRadius: 3)
    static let panel = RoundedRectangle(cornerRadius: 4)
    static let sheet = UnevenRoundedRectangle(topLeadingRadius: 8, topTrailingRadius: 8)
}
