package dev.alessiodam.kith.chat

import androidx.compose.runtime.Composable
import dev.alessiodam.kith.members.MembersModel
import dev.alessiodam.kith.state.PeopleModel
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Sheet

fun readersOf(rows: List<ChatRow>, message: String): List<String> =
    rows.dropWhile { it !is ChatRow.Text || it.message.id.value != message }
        .flatMap { (it as? ChatRow.Text)?.message?.readBy.orEmpty() }
        .distinct()

@Composable
fun ReadersSheet(
    readers: List<String>,
    people: PeopleModel,
    members: MembersModel?,
    onOpen: (String, String) -> Unit,
    onClosed: () -> Unit,
) {
    Sheet(onClosed, title = "Read by") { sheet ->
        if (readers.isEmpty()) {
            Note("Nobody has read this yet.")
        }
        readers.forEach { userId ->
            val member = members?.find(userId)
            val name = people.name(userId, member?.name ?: localPart(userId))
            ListRow(
                name,
                onClick = { sheet.close { onOpen(userId, name) } },
                leading = { Avatar(userId, member?.avatar, Sizes.AvatarList) },
            )
        }
    }
}
