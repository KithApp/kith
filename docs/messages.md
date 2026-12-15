# Messages

Right-click a message for everything you can do with it. On the phone, press and hold it.

## Write

++enter++ sends, ++shift+enter++ starts a new line. To fix your last message, press ++up++ in an empty message box.

Kith understands Markdown:

| You write | You get |
| --- | --- |
| `**bold**` | **bold** |
| `*italic*` | *italic* |
| `` `code` `` | `code` |
| `[text](https://example.org)` | A link |
| `> quote` | A quote |
| `- item` | A list |
| <code>&#124;&#124;secret&#124;&#124;</code> | A spoiler, hidden until someone clicks it |

Three backticks before and after several lines make a code block.

Type `@` to mention a person, `@room` to mention everyone, `#` to link a room and `:` for an emoji.

## Send more than text

Use the buttons next to the message box to send files, voice messages of up to 30 minutes, polls and places. On a computer you can also drop files into the chat or paste them with ++ctrl+v++.

Kith never reads where you are. To share a place, paste a map link or coordinates.

## Reply, react and forward

- **Reply** answers a message in the room. **Create thread** starts a side conversation, so the room stays tidy.
- **React** with any emoji. You choose the ones shown first under **Settings**, **Emoji**.
- **Forward** sends a message to another room. Kith asks first if that room is not encrypted.
- **Pin** keeps a message in the list of pinned messages at the top of the room.
- **Edit** and **Delete** change it for everyone. Click **Edited** to see the older versions.

## Search

Press ++ctrl+f++ to search this room, this space or all rooms. Add filters to find it faster:

| Filter | Finds |
| --- | --- |
| `from:bob` | Messages from Bob |
| `in:general` | Messages in a room |
| `has:image`, `has:file`, `has:link` | Messages with one of these |
| `before:2026-12-01`, `after:2026-11-01` | Messages from a time |

Use quotes for words that belong together: `in:"Old Workshop" "lunch plans"`.

Your homeserver can't read encrypted rooms, so Kith searches those on your device, newest messages first. Choose **Keep looking** to go further back.

## Commands

Type `/` at the start of a message:

| Command | What it does |
| --- | --- |
| `/me <action>` | Describes what you are doing |
| `/shrug`, `/tableflip`, `/unflip`, `/lenny` | Adds the face to your message |
| `/rgif [tag]` | Sends a random GIF from your favorites |
| `/poll [question]` | Starts a poll |
| `/topic <text>` | Changes the topic of the room |
| `/nick <name>` | Changes your display name |
| `/invite`, `/kick`, `/ban`, `/unban <user ID>` | Invites, removes, bans or unbans someone |
| `/dm <user ID>` | Starts a direct message |
| `/join <address>` | Joins a room |
| `/leave` | Leaves the room |

To send a message that starts with `/`, write `//`.
