package dev.alessiodam.kith.settings

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Line
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Slider
import dev.alessiodam.kith.ui.SwitchRow
import kotlin.math.roundToInt

private const val LOUDEST = 200f

@Composable
fun VoicePage(state: AppState, back: () -> Unit) = SettingsPage(
    "Voice",
    "Your phone picks the microphone and the speaker. You can switch the sound output during a call.",
    back,
) {
    val now = state.preferences.now
    val apply = { state.call.apply(state.preferences.now) }
    Group("Volume") {
        Volume("Input volume", now.inputVolume, apply) { level ->
            state.preferences.change { it.copy(inputVolume = level) }
        }
        Volume("Output volume", now.outputVolume, apply) { level ->
            state.preferences.change { it.copy(outputVolume = level) }
        }
    }
    Group("Microphone") {
        SwitchRow(
            "Noise suppression",
            now.noiseSuppression,
            { on ->
                state.preferences.change { it.copy(noiseSuppression = on) }
                apply()
            },
            detail = "Filters out fans, keyboards and other background noise.",
        )
    }
}

@Composable
internal fun Volume(title: String, level: Int, onSettled: () -> Unit, onChange: (Int) -> Unit) {
    ListRow(title) {
        Line("$level%", style = LocalType.current.label, color = Palette.Muted)
    }
    Slider(
        level / LOUDEST,
        title,
        { onChange((it * LOUDEST).roundToInt()) },
        Modifier.padding(horizontal = Sizes.FieldPadding),
        onSettled,
    )
}
