package dev.alessiodam.kith.compose

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import dev.alessiodam.kith.picker.EmojiCell
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Shapes
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Glyph
import dev.alessiodam.kith.ui.Line

private val MaxHeight = 260.dp

@Composable
fun CompletionList(completion: Completion, onPick: (CompletionItem) -> Unit) {
    Column(
        Modifier
            .padding(horizontal = Sizes.Gap)
            .padding(bottom = Sizes.Gap / 2)
            .fillMaxWidth()
            .clip(Shapes.Panel)
            .background(Palette.Surface)
            .border(Sizes.Line, Palette.PopoverLine, Shapes.Panel)
            .heightIn(max = MaxHeight)
            .verticalScroll(rememberScrollState()),
    ) {
        completion.items.forEach { Item(it) { onPick(it) } }
    }
}

@Composable
private fun Item(item: CompletionItem, onClick: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .defaultMinSize(minHeight = Sizes.Row)
            .padding(horizontal = Sizes.FieldPadding),
        horizontalArrangement = Arrangement.spacedBy(Sizes.FieldPadding),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        when (item) {
            is CompletionItem.Command -> {
                Column(Modifier.padding(vertical = Sizes.Gap / 2)) {
                    Line("/${item.command.name} ${item.command.usage}".trim())
                    Line(item.command.description, style = LocalType.current.small)
                }
            }
            is CompletionItem.Person -> {
                val suggestion = item.suggestion
                val id = suggestion.id
                if (id == null) {
                    Glyph(Icons.Mention)
                } else {
                    Avatar(id, suggestion.avatar, Sizes.AvatarList)
                }
                Line(suggestion.label, Modifier.weight(1f, fill = false))
                Line(
                    suggestion.detail,
                    Modifier.weight(1f, fill = false),
                    style = LocalType.current.small,
                )
            }
            is CompletionItem.Symbol -> {
                Box(Modifier.size(Sizes.AvatarTimeline)) {
                    EmojiCell(item.emoji, Sizes.AvatarSmall, onClick)
                }
                Line(item.emoji.shortcode?.let { ":${it.trim(':')}:" } ?: item.emoji.key)
            }
        }
    }
}
