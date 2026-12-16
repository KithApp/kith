package dev.alessiodam.kith.settings

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Header
import dev.alessiodam.kith.ui.Keyboards
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Prompt
import dev.alessiodam.kith.ui.SecretField
import dev.alessiodam.kith.ui.SectionLabel
import dev.alessiodam.kith.ui.SwitchRow

@Composable
fun SettingsPage(
    title: String,
    hint: String?,
    onBack: () -> Unit,
    bottom: @Composable () -> Unit = {},
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        Modifier
            .fillMaxSize()
            .background(Palette.Background)
            .imePadding(),
    ) {
        Header(title, back = onBack)
        Box(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState()),
            contentAlignment = Alignment.TopCenter,
        ) {
            Column(
                Modifier
                    .widthIn(max = Sizes.PageWidth)
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .padding(Sizes.Gap),
            ) {
                hint?.let { Note(it) }
                content()
            }
        }
        bottom()
    }
}

@Composable
fun Group(title: String, content: @Composable ColumnScope.() -> Unit) {
    SectionLabel(title)
    Column(content = content)
}

@Composable
fun Fact(title: String, detail: String? = null) =
    ListRow(title, detail = detail, titleLines = Int.MAX_VALUE)

@Composable
fun ActionRow(
    title: String,
    detail: String?,
    action: String,
    onClick: () -> Unit,
    danger: Boolean = false,
    primary: Boolean = false,
    enabled: Boolean = true,
) {
    ListRow(title, detail = detail, titleLines = 2) {
        Button(
            action,
            onClick,
            kind = when {
                danger -> ButtonKind.Danger
                primary -> ButtonKind.Primary
                else -> ButtonKind.Plain
            },
            enabled = enabled,
        )
    }
}

@Composable
fun SaveField(
    label: String,
    onSave: (String) -> Unit,
    given: String = "",
    accept: String = "Save",
    keyboard: KeyboardOptions = Keyboards.Sentences,
    problemOf: (String) -> String? = { null },
) {
    val input = remember(given) { TextFieldState(given) }
    var problem by remember(given) { mutableStateOf<String?>(null) }
    val save = {
        val typed = input.trimmed()
        problem = if (typed.isEmpty()) null else problemOf(typed)
        if (typed.isNotEmpty() && problem == null) {
            onSave(typed)
            if (given.isEmpty()) {
                input.clearText()
            }
        }
    }
    Field(
        input,
        label,
        Modifier.padding(horizontal = Sizes.FieldPadding),
        keyboard = keyboard,
        onDone = save,
    ) { Button(accept, save) }
    problem?.let { Note(it, color = Palette.Error) }
}

class Input(val label: String, val secret: Boolean = false, val given: String = "")

class Form(
    val title: String,
    val hint: String,
    val accept: String,
    val inputs: List<Input> = emptyList(),
    val option: String? = null,
    val danger: Boolean = false,
    val repeats: Boolean = false,
    val onAccept: (values: List<String>, option: Boolean) -> Unit,
)

@Composable
fun FormPrompt(form: Form, onClose: () -> Unit) {
    val fields = remember(form) { form.inputs.map { TextFieldState(it.given) } }
    var option by remember(form) { mutableStateOf(false) }
    var problem by remember(form) { mutableStateOf<String?>(null) }
    val accept = {
        val values = form.inputs.mapIndexed { index, input ->
            if (input.secret) fields[index].text.toString() else fields[index].trimmed()
        }
        when {
            values.any { it.isEmpty() } -> problem = "Fill this in first."
            form.repeats && values[0] != values[1] ->
                problem = "The two entries are not the same."
            else -> {
                onClose()
                form.onAccept(values, option)
            }
        }
    }
    Prompt(
        form.title,
        form.accept,
        accept,
        onClose,
        hint = form.hint,
        danger = form.danger,
        error = problem,
    ) {
        form.inputs.forEachIndexed { index, input ->
            val done = accept.takeIf { index == form.inputs.lastIndex }
            if (input.secret) {
                SecretField(fields[index], input.label, onDone = done)
            } else {
                Field(fields[index], input.label, keyboard = Keyboards.Url, onDone = done)
            }
        }
        form.option?.let { SwitchRow(it, option, { option = it }) }
    }
}
