package dev.alessiodam.kith.spaces

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.core.AvatarChange
import dev.alessiodam.kith.core.ProfileCommand
import dev.alessiodam.kith.settings.rememberPicturePicker
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Prompt

@Composable
fun SpaceProfilePrompt(state: AppState, space: Overlay.SpaceProfile, onClose: () -> Unit) {
    val name = rememberTextFieldState()
    var picture by remember { mutableStateOf<AvatarChange>(AvatarChange.Keep) }
    val pick = rememberPicturePicker(state) { picture = AvatarChange.Set(it) }
    Prompt(
        "Space profile for ${space.name}",
        "Save",
        {
            val nickname = name.trimmed().ifEmpty { null }
            state.client.profile(ProfileCommand.SetServerProfile(space.id, nickname, picture))
            onClose()
        },
        onClose,
        hint = "Your nickname and picture in this space and all of its rooms you have joined. Leave the nickname empty to use your global name. Changing your global name later replaces it.",
    ) {
        Field(name, "Nickname")
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Sizes.Gap)) {
            Button("Change picture", pick)
            Button("Use global picture", { picture = AvatarChange.Remove })
        }
        Note(
            when (picture) {
                AvatarChange.Keep -> "Keeps your current picture in this space."
                AvatarChange.Remove -> "Uses your global picture."
                is AvatarChange.Set -> "Uses the new picture."
            },
        )
    }
}
