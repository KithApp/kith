package dev.alessiodam.kith.rooms

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import dev.alessiodam.kith.core.Connection
import dev.alessiodam.kith.core.RecoveryStatus
import dev.alessiodam.kith.theme.Icon
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Glyph
import dev.alessiodam.kith.ui.Header
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.Line
import dev.alessiodam.kith.ui.MenuRow
import dev.alessiodam.kith.ui.MessageSkeleton
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Separator

private const val TALL_ENOUGH = 480

@Composable
fun RoomsScreen(
    view: RoomsView,
    newVersion: String?,
    actions: RoomsActions,
    modifier: Modifier = Modifier,
    requests: @Composable () -> Unit = {},
) {
    Row(
        modifier
            .fillMaxSize()
            .background(Palette.Rail)
            .windowInsetsPadding(WindowInsets.displayCutout.only(WindowInsetsSides.Horizontal)),
    ) {
        Rail(
            view,
            actions,
            Modifier
                .statusBarsPadding()
                .navigationBarsPadding(),
        )
        Box(
            Modifier
                .fillMaxHeight()
                .width(Sizes.Line)
                .background(Palette.Line),
        )
        Column(
            Modifier
                .fillMaxHeight()
                .weight(1f)
                .background(Palette.Surface),
        ) {
            SidebarHeader(view, actions)
            Box(Modifier.weight(1f)) { SidebarList(view, actions) }
            ConnectionLine(view.connection)
            if (LocalConfiguration.current.screenHeightDp >= TALL_ENOUGH) {
                EncryptionLine(view.recovery, actions.encryption)
            }
            requests()
            newVersion?.let {
                AskLine(Icons.Package, "Get Kith $it", null, actions.download, actions.dismissVersion)
            }
            view.own?.let { UserPanel(it, actions) }
        }
    }
}

@Composable
private fun SidebarHeader(view: RoomsView, actions: RoomsActions) {
    val inSpace = view.space != null
    Header(
        view.title,
        background = Palette.Surface,
        onTitle = if (inSpace) actions.spaceMenu else null,
    ) {
        IconButton(Icons.Search, "Find a room or person", actions.switcher)
        if (inSpace) {
            IconButton(Icons.More, "Space menu", actions.spaceMenu)
        } else {
            IconButton(Icons.Add, "Join a room or message someone", actions.newMessage)
        }
    }
}

@Composable
private fun SidebarList(view: RoomsView, actions: RoomsActions) {
    if (view.loading) {
        MessageSkeleton()
        return
    }
    val rows = view.navigation.sidebar
    if (rows.all { it is SidebarRow.MyDevices }) {
        val text = if (view.space == null) {
            "No rooms or direct messages yet."
        } else {
            "No rooms here yet."
        }
        Column(Modifier.padding(vertical = Sizes.Gap)) {
            rows.forEach { SidebarItem(it, view, actions) }
            Note(text, Modifier.padding(Sizes.FieldPadding))
        }
        return
    }
    key(view.place) {
        LazyColumn(
            Modifier.fillMaxSize(),
            state = rememberLazyListState(),
            contentPadding = PaddingValues(vertical = Sizes.Gap),
        ) {
            if (view.navigation.joinHint) {
                item("hint") { Note("Tap a room to join it.") }
            }
            items(rows, key = { it.key }, contentType = { it::class }) { row ->
                SidebarItem(row, view, actions)
            }
        }
    }
}

@Composable
fun ConnectionLine(connection: Connection) {
    val text = when (connection) {
        Connection.ONLINE, Connection.LOCKED -> return
        Connection.OFFLINE -> "No connection, trying again"
        Connection.FAILING -> "Your homeserver is not answering"
    }
    Separator()
    Row(
        Modifier.padding(horizontal = Sizes.FieldPadding, vertical = Sizes.Gap),
        horizontalArrangement = Arrangement.spacedBy(Sizes.Gap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Glyph(Icons.AlertCircle, size = Sizes.AvatarSmall, color = Palette.Idle)
        Line(text, style = LocalType.current.label, color = Palette.Idle)
    }
}

@Composable
private fun EncryptionLine(recovery: RecoveryStatus, onOpen: (RecoveryStatus) -> Unit) {
    val (icon, text) = when (recovery) {
        RecoveryStatus.INCOMPLETE -> Icons.Key to "Unlock encrypted messages"
        RecoveryStatus.DISABLED -> Icons.ShieldLock to "Set up recovery"
        RecoveryStatus.UNVERIFIED -> Icons.ShieldAlert to "Verify this device"
        else -> return
    }
    Separator()
    MenuRow(icon, text, { onOpen(recovery) }, opens = true)
}

@Composable
fun AskLine(
    icon: Icon,
    label: String,
    detail: String?,
    onAccept: () -> Unit,
    onDismiss: () -> Unit,
) {
    Separator()
    Row(verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.weight(1f)) { MenuRow(icon, label, onAccept, detail = detail) }
        IconButton(Icons.Close, "Not now", onDismiss)
    }
}

@Composable
private fun UserPanel(own: OwnPerson, actions: RoomsActions) {
    Separator()
    Row(
        Modifier
            .fillMaxWidth()
            .background(Palette.Field)
            .navigationBarsPadding()
            .defaultMinSize(minHeight = Sizes.Header)
            .padding(end = Sizes.Gap / 2),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Row(
            Modifier
                .weight(1f)
                .clickable(onClickLabel = "Open your profile", onClick = actions.profile)
                .defaultMinSize(minHeight = Sizes.Header)
                .padding(horizontal = Sizes.FieldPadding),
            horizontalArrangement = Arrangement.spacedBy(Sizes.FieldPadding),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Avatar(
                own.userId,
                own.avatar,
                Sizes.AvatarTimeline,
                presence = presenceColor(own.presence),
                around = Palette.Field,
            )
            Column {
                Line(own.name, style = LocalType.current.strong)
                Line(ownStatus(own), style = LocalType.current.small)
            }
        }
        IconButton(Icons.Settings, "Settings", actions.settings)
    }
}
