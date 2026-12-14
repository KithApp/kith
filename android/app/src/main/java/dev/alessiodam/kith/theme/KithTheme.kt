package dev.alessiodam.kith.theme

import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.text.selection.LocalTextSelectionColors
import androidx.compose.foundation.text.selection.TextSelectionColors
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf

val LocalType = staticCompositionLocalOf<Type> { error("KithTheme is missing") }

@Composable
fun KithTheme(type: Type, content: @Composable () -> Unit) {
    CompositionLocalProvider(
        LocalType provides type,
        LocalIndication provides PressIndication,
        LocalTextSelectionColors provides TextSelectionColors(Palette.Accent, Palette.Selection),
        content = content,
    )
}
