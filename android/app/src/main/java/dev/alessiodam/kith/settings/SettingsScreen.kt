package dev.alessiodam.kith.settings

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.core.AccountCommand
import dev.alessiodam.kith.core.ExploreCommand
import dev.alessiodam.kith.core.IdentityCommand
import dev.alessiodam.kith.core.ProfileCommand
import dev.alessiodam.kith.core.SecurityCommand
import dev.alessiodam.kith.packs.PacksPage
import dev.alessiodam.kith.rooms.ownStatus
import dev.alessiodam.kith.rooms.presenceColor
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Icon
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Glyph
import dev.alessiodam.kith.ui.Header
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.MenuRow
import dev.alessiodam.kith.ui.Panes
import dev.alessiodam.kith.ui.SectionLabel

enum class Section(val group: String, val label: String, val icon: Icon) {
    Profile("You", "Profile", Icons.Account),
    Accounts("You", "Accounts", Icons.Members),
    Account("You", "Login and contact", Icons.Email),
    Sessions("You", "Sessions", Icons.Device),
    Encryption("You", "Encryption", Icons.ShieldLock),
    Identity("You", "Being found", Icons.Search),
    BlockLists("You", "Block lists", Icons.Ban),
    Privacy("App", "Privacy", Icons.EyeOff),
    Appearance("App", "Appearance", Icons.Image),
    Voice("App", "Voice", Icons.Microphone),
    Notifications("App", "Notifications", Icons.BellOutline),
    Emoji("App", "Emoji", Icons.Emoji),
    Gifs("App", "GIFs", Icons.Star),
    Advanced("App", "Advanced", Icons.Settings),
    About("App", "About", Icons.Source),
}

@Composable
fun SettingsScreen(state: AppState, opened: Section?, onBack: () -> Unit) {
    var section by rememberSaveable { mutableStateOf(opened) }
    var last by rememberSaveable { mutableStateOf(Section.Profile) }
    section?.let { last = it }
    LaunchedEffect(Unit) {
        val client = state.client
        client.profile(ProfileCommand.LoadOwn)
        client.account(AccountCommand.Load)
        client.security(SecurityCommand.LoadDevices)
        client.identity(IdentityCommand.Load)
        client.explore(ExploreCommand.LoadIgnored)
        client.loadStorageProtection()
    }
    Panes(
        section != null,
        { section = null },
        below = { SectionList(state, onBack) { section = it } },
        empty = { SectionPage(state, last, onBack) },
    ) { SectionPage(state, last) { section = null } }
}

@Composable
private fun SectionPage(state: AppState, section: Section, back: () -> Unit) = when (section) {
    Section.Profile -> ProfilePage(state, back)
    Section.Accounts -> AccountsPage(state, back)
    Section.Account -> AccountPage(state, back)
    Section.Sessions -> SessionsPage(state, back)
    Section.Encryption -> EncryptionPage(state, back)
    Section.Identity -> IdentityPage(state, back)
    Section.BlockLists -> BlockListsPage(state, back)
    Section.Privacy -> PrivacyPage(state, back)
    Section.Appearance -> AppearancePage(state, back)
    Section.Voice -> VoicePage(state, back)
    Section.Notifications -> NotificationsPage(state, back)
    Section.Emoji -> PacksPage(state, null, back)
    Section.Gifs -> GifsPage(state, back)
    Section.Advanced -> AdvancedPage(state, back)
    Section.About -> AboutPage(state, back)
}

@Composable
private fun SectionList(state: AppState, onBack: () -> Unit, onOpen: (Section) -> Unit) {
    Column(
        Modifier
            .fillMaxSize()
            .background(Palette.Surface),
    ) {
        Header("Settings", background = Palette.Surface, back = onBack)
        Column(
            Modifier
                .verticalScroll(rememberScrollState())
                .navigationBarsPadding()
                .padding(Sizes.Gap),
        ) {
            state.rooms.view.own?.let { own ->
                ListRow(
                    own.name,
                    detail = "${own.userId}\n${ownStatus(own)}",
                    onClick = { state.overlay = Overlay.Status },
                    leading = {
                        Avatar(
                            own.userId,
                            own.avatar,
                            Sizes.AvatarRail,
                            presence = presenceColor(own.presence),
                            around = Palette.Surface,
                        )
                    },
                ) { Glyph(Icons.Edit, label = "Change your status") }
            }
            Section.entries.groupBy { it.group }.forEach { (group, sections) ->
                SectionLabel(group)
                sections.forEach { section ->
                    MenuRow(section.icon, section.label, { onOpen(section) }, opens = true)
                }
            }
            Box(Modifier.padding(top = Sizes.Gap)) {
                MenuRow(Icons.LogOut, "Sign out", {
                    state.overlay = Overlay.Confirm(
                        "Sign out?",
                        "Sign out",
                        "Make sure you have your recovery key or another device, or you lose your encrypted messages.",
                        danger = true,
                    ) { state.client.logout() }
                }, danger = true)
            }
        }
    }
}
