package dev.alessiodam.kith.compose

import androidx.compose.runtime.Immutable
import dev.alessiodam.kith.core.Emoji
import dev.alessiodam.kith.core.EmojiIndex
import dev.alessiodam.kith.core.Member
import dev.alessiodam.kith.core.Mention
import dev.alessiodam.kith.core.PeopleIndex
import dev.alessiodam.kith.core.RoomIndex
import dev.alessiodam.kith.core.RoomRights
import dev.alessiodam.kith.core.SlashCommand
import dev.alessiodam.kith.core.Suggestion
import dev.alessiodam.kith.core.commandQuery
import dev.alessiodam.kith.core.matchingCommands
import dev.alessiodam.kith.core.mentionQuery
import dev.alessiodam.kith.core.mentionText
import dev.alessiodam.kith.core.shortcodeQuery
import dev.alessiodam.kith.picker.EmojiModel
import dev.alessiodam.kith.picker.insertedText
import dev.alessiodam.kith.state.PeopleModel
import dev.alessiodam.kith.state.RoomsModel
import dev.alessiodam.kith.state.allows
import dev.alessiodam.kith.state.allowsCommand
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private const val LIMIT = 8u

@Immutable
sealed interface CompletionItem {
    val insert: String

    class Command(val command: SlashCommand) : CompletionItem {
        override val insert get() = command.insertText
    }

    class Person(val suggestion: Suggestion) : CompletionItem {
        val mention: Mention get() = suggestion.mention
        override val insert = mentionText(mention) + " "
    }

    class Symbol(val emoji: Emoji) : CompletionItem {
        override val insert = insertedText(emoji).trimEnd() + " "
    }
}

@Immutable
class Completion(val units: Int, val items: List<CompletionItem>)

class Completer(
    private val people: PeopleModel,
    private val rooms: RoomsModel,
    private val emoji: EmojiModel,
    private val members: () -> List<Member>,
    private val rights: () -> RoomRights?,
    private val findMembers: (String) -> Unit,
) {
    private val peopleIndex = Kept<PeopleIndex>()
    private val roomIndex = Kept<RoomIndex>()
    private val emojiIndex = Kept<EmojiIndex>()

    val tone get() = emoji.settings.skinTone

    fun allows(command: String) = rights().allowsCommand(command)

    suspend fun complete(before: String, roomId: String): Completion? {
        commandQuery(before)?.let { query ->
            val commands = matchingCommands(query.text).filter { allows(it.name) }.map { CompletionItem.Command(it) }
            return completion(query.units, commands)
        }
        mentionQuery(before)?.let { query ->
            val found = if (query.rooms) {
                findRooms(query.text, roomId)
            } else {
                findMembers(query.text)
                findPeople(query.text)
            }
            return completion(query.units, found.map { CompletionItem.Person(it) })
        }
        val query = shortcodeQuery(before) ?: return null
        emoji.ensurePacks()
        val packs = emoji.packs?.packs.orEmpty()
        val favorites = emoji.settings.favorites
        val index = emojiIndex.get(packs, favorites, tone) { EmojiIndex(packs, favorites, tone) }
        val found = withContext(Dispatchers.Default) { index.search(query.text, LIMIT) }
        return completion(query.units, found.map { CompletionItem.Symbol(it) })
    }

    private suspend fun findPeople(text: String): List<Suggestion> {
        val listed = members()
        val names = people.nicknames
        val everyone = rights().allows(RoomRights::mentionRoom)
        val index = peopleIndex.get(listed, names, everyone) {
            PeopleIndex(listed, names, people.userId, everyone)
        }
        return withContext(Dispatchers.Default) { index.search(text) }
    }

    private suspend fun findRooms(text: String, current: String): List<Suggestion> {
        val listed = rooms.all
        val spaces = rooms.spaces
        val index = roomIndex.get(listed, spaces) { RoomIndex(listed, spaces) }
        return withContext(Dispatchers.Default) { index.search(text, current) }
    }

    private fun completion(units: UInt, items: List<CompletionItem>) =
        if (items.isEmpty()) null else Completion(units.toInt(), items)
}

private class Kept<T : AutoCloseable> {
    private var inputs: List<Any?> = emptyList()
    private var value: T? = null

    fun get(vararg given: Any?, build: () -> T): T {
        val known = value
        if (known != null && inputs.size == given.size && inputs.zip(given).all { (a, b) -> same(a, b) }) {
            return known
        }
        inputs = given.toList()
        return build().also { value = it }
    }

    private fun same(known: Any?, given: Any?) =
        known === given || known is Boolean && known == given || known is UByte && known == given
}
