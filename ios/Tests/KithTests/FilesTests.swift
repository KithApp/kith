import Testing
@testable import Kith

struct FilesTests {
    @Test func namesFromOthersCanNotLeaveTheFolder() {
        #expect(safeName("../../etc/passwd") == "_.._etc_passwd")
        #expect(safeName(" photo.jpg ") == "photo.jpg")
        #expect(safeName("..") == "file")
        #expect(safeName("a\nb.txt") == "a_b.txt")
    }
}
