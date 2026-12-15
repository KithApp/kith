import Testing
@testable import Kith

struct PickerTests {
    @Test func emojiThePhoneCanNotDrawAreHidden() {
        #expect(isDrawn("😀"))
        #expect(isDrawn("👩‍👩‍👧"))
        #expect(!isDrawn("\u{E000}"))
        #expect(!isDrawn("ab"))
    }
}
