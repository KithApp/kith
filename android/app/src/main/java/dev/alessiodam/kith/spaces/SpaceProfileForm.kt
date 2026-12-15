package dev.alessiodam.kith.spaces

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.compose.rememberPicturePicker
import dev.alessiodam.kith.core.AvatarChange
import dev.alessiodam.kith.core.ProfileCommand
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.PictureTile
import dev.alessiodam.kith.ui.SheetForm
import dev.alessiodam.kith.ui.SwitchRow

@Composable
fun SpaceProfileForm(state: AppState, space: Overlay.SpaceProfile, onClosed: () -> Unit) {
    val name = rememberTextFieldState()
    var picture by remember { mutableStateOf<AvatarChange>(AvatarChange.Keep) }
    val pick = rememberPicturePicker(state) { picture = AvatarChange.Set(it) }
    SheetForm(
        "Space profile for ${space.name}",
        "Save",
        { sheet ->
            val nickname = name.trimmed().ifEmpty { null }
            val command = ProfileCommand.SetServerProfile(space.id, nickname, picture)
            sheet.close { state.client.profile(command) }
        },
        onClosed,
        hint = "Only for this space and its rooms. Changing your global name later replaces the nickname.",
    ) {
        val chosen = (picture as? AvatarChange.Set)?.value
        Row(
            horizontalArrangement = Arrangement.spacedBy(Sizes.FieldPadding),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            PictureTile(chosen, "Choose a picture", pick)
            Field(name, "Nickname, or empty for your global name", Modifier.weight(1f))
        }
        val global = picture == AvatarChange.Remove
        SwitchRow(
            "Use global picture",
            global,
            { picture = if (it) AvatarChange.Remove else AvatarChange.Keep },
            detail = "Your picture here stays as it is.".takeIf { chosen == null && !global },
        )
    }
}
