import KithCore
import Testing
@testable import Kith

private final class RecordingClient: Client, @unchecked Sendable {
    var calls: [String] = []

    init() { super.init(noHandle: NoHandle()) }

    required init(unsafeFromHandle handle: UInt64) { super.init(unsafeFromHandle: handle) }

    override func register(homeserver: String, user: String, password: String) { calls.append("register") }
    override func login(homeserver: String, user: String, password: String) { calls.append("login") }
    override func discoverLogin(homeserver: String) { calls.append("discoverLogin") }
    override func cancelLogin() { calls.append("cancelLogin") }
    override func loadLoginIcon(homeserver: String, icon: MediaRef) { calls.append("loadLoginIcon") }
    override func resetPassword(homeserver: String, email: String, newPassword: String, logOutDevices: Bool) {
        calls.append("resetPassword")
    }
}

@MainActor
struct LoginStateTests {
    private let client = RecordingClient()
    private let methods = LoginMethods(
        homeserver: "localhost", password: true, oauth: false, deviceCode: false, qrCode: false,
        ssoPreferred: false, registration: true, providers: []
    )

    @Test func differentPasswordsAreNeverSent() {
        let state = LoginState(client)
        state.discovered(methods)
        state.show(.register)
        state.user = "alice"
        state.password = "one"
        state.repeated = "two"
        state.submit()
        #expect(state.error == "The two passwords are not the same.")
        state.repeated = "one"
        state.submit()
        state.submit()
        #expect(client.calls == ["register"])
    }

    @Test func backLeavesOneStepAtATime() {
        let state = LoginState(client)
        state.discovered(methods)
        state.show(.reset)
        state.back()
        #expect(state.page == .logIn)
        #expect(state.methods == methods)
        state.back()
        #expect(state.methods == nil)
        #expect(!state.goesBack)
    }
}
