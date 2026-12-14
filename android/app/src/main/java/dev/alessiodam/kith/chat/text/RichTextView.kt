package dev.alessiodam.kith.chat.text

import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.InlineTextContent
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.Placeholder
import androidx.compose.ui.text.PlaceholderVerticalAlign
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import dev.alessiodam.kith.chat.DrawnPicture
import dev.alessiodam.kith.core.BlockKind
import dev.alessiodam.kith.core.MediaRef
import dev.alessiodam.kith.state.LocalEmojiImages
import dev.alessiodam.kith.state.Picture
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Shapes
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Text

private val QuoteBar = 2.dp
private val ListIndent = 20.dp
private val MarkerWidth = 18.dp
private val CellWidth = 220.dp
private val EmoticonSize = 1.5.em
private val EmoticonPixels = 32.dp
private val JumboSize = 44.sp
private val HeadingSizes = listOf(22.sp, 20.sp, 18.sp)

@Composable
fun RichTextView(
    text: PreparedText,
    revealed: Set<Int>,
    style: TextStyle = LocalType.current.body,
    modifier: Modifier = Modifier,
) {
    val base = if (text.jumbo) style.copy(fontSize = JumboSize, lineHeight = 1.15.em) else style
    Column(modifier) {
        text.parts.forEach { part ->
            when (part) {
                is TextPart.Plain -> PlainPart(part, revealed, base)
                is TextPart.Table -> TablePart(part, revealed, base)
            }
        }
    }
}

@Composable
private fun PlainPart(part: TextPart.Plain, revealed: Set<Int>, base: TextStyle) {
    val indent = Modifier.padding(start = ListIndent * part.block.indent.toInt())
    if (!part.quoted) {
        Box(indent) { PartBody(part, revealed, base) }
        return
    }
    Box(
        Modifier
            .drawBehind { drawRect(Palette.Dim, size = Size(QuoteBar.toPx(), size.height)) }
            .padding(start = Sizes.Gap + QuoteBar)
            .then(indent),
    ) {
        PartBody(part, revealed, base.copy(color = Palette.TextSecondary))
    }
}

@Composable
private fun PartBody(part: TextPart.Plain, revealed: Set<Int>, base: TextStyle) {
    when (part.block.kind) {
        BlockKind.RULE -> Box(
            Modifier
                .padding(vertical = Sizes.Gap)
                .fillMaxWidth()
                .height(Sizes.Line)
                .background(Palette.PopoverLine),
        )
        BlockKind.HEADING -> {
            val level = part.block.level.toInt().coerceAtLeast(1) - 1
            val style = base.copy(
                fontSize = HeadingSizes.getOrElse(level) { base.fontSize },
                fontWeight = FontWeight.SemiBold,
                color = Palette.TextBright,
            )
            PassageText(part.passage, revealed, style, Modifier.padding(vertical = Sizes.Gap / 2))
        }
        BlockKind.CODE -> CodeBlock(part, revealed)
        BlockKind.LIST_ITEM -> Row(horizontalArrangement = Arrangement.spacedBy(Sizes.Gap / 2)) {
            Text(
                part.marker.orEmpty(),
                Modifier.widthIn(min = MarkerWidth),
                style = base,
                color = Palette.TextSecondary,
            )
            PassageText(part.passage, revealed, base)
        }
        else -> PassageText(part.passage, revealed, base)
    }
}

@Composable
private fun CodeBlock(part: TextPart.Plain, revealed: Set<Int>) {
    Column(
        Modifier
            .padding(vertical = Sizes.Gap / 2)
            .clip(Shapes.Small)
            .background(Palette.Surface)
            .fillMaxWidth()
            .horizontalScroll(rememberScrollState())
            .padding(Sizes.FieldPadding),
    ) {
        part.block.language?.let { Text(it, style = LocalType.current.small) }
        PassageText(part.passage, revealed, LocalType.current.code, wraps = false)
    }
}

@Composable
private fun TablePart(table: TextPart.Table, revealed: Set<Int>, base: TextStyle) {
    Row(
        Modifier
            .padding(vertical = Sizes.Gap / 2)
            .clip(Shapes.Small)
            .horizontalScroll(rememberScrollState()),
    ) {
        for (column in 0..<table.columns) {
            Column(
                Modifier
                    .widthIn(max = CellWidth)
                    .width(IntrinsicSize.Max),
            ) {
                table.lines.forEach { line -> Cell(line, column, revealed, base) }
            }
        }
    }
}

@Composable
private fun Cell(line: TableLine, column: Int, revealed: Set<Int>, base: TextStyle) {
    val style = if (line.header) {
        base.copy(fontWeight = FontWeight.SemiBold, color = Palette.TextBright)
    } else {
        base
    }
    Box(
        Modifier
            .fillMaxWidth()
            .background(if (line.header) Palette.Field else Palette.Surface)
            .padding(horizontal = Sizes.FieldPadding, vertical = Sizes.Gap / 2),
    ) {
        val cell = line.cells.getOrNull(column)
        if (cell == null) {
            Text("", style = style, lines = 1)
        } else {
            PassageText(cell, revealed, style, wraps = false)
        }
    }
}

@Composable
private fun PassageText(
    passage: Passage,
    revealed: Set<Int>,
    style: TextStyle,
    modifier: Modifier = Modifier,
    wraps: Boolean = true,
) {
    val text = remember(passage, revealed) { passage.shown(revealed) }
    BasicText(
        text,
        modifier,
        style = style,
        softWrap = wraps,
        inlineContent = remember(passage) { emoticons(passage.emoticons) },
    )
}

private fun emoticons(media: List<MediaRef>): Map<String, InlineTextContent> =
    media.associate { emoticon ->
        val size = Placeholder(EmoticonSize, EmoticonSize, PlaceholderVerticalAlign.TextCenter)
        emoticon.key to InlineTextContent(size) { alt -> Emoticon(emoticon, alt) }
    }

@Composable
fun Emoticon(
    media: MediaRef,
    alt: String,
    modifier: Modifier = Modifier,
    size: Dp = EmoticonPixels,
) {
    val images = LocalEmojiImages.current
    val pixels = with(LocalDensity.current) { size.roundToPx() }
    val picture = images?.get(media, false, pixels)
    if (picture is Picture.Ready) {
        DrawnPicture(
            picture,
            modifier
                .fillMaxSize()
                .semantics { contentDescription = alt },
            fits = true,
        )
        return
    }
    LaunchedEffect(media, pixels) { images?.load(media, false, pixels) }
    Box(
        modifier
            .fillMaxSize()
            .background(Palette.Field, Shapes.Small),
    )
}
