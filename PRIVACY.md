# Privacy

Kith is a Matrix client. The people who make Kith run no servers for it and collect no data about you. Kith has no ads, no analytics and no tracking.

## What leaves your device

- **Your homeserver** gets everything a Matrix account needs: your login, your messages, your files, your contacts and your settings that sync. Messages in encrypted rooms are encrypted on your device before they leave it. Your homeserver's own privacy policy applies to what it stores.
- **Calls** go through the call server your homeserver names.
- **Link previews** are made by your homeserver. In encrypted rooms this is off unless you turn it on in the settings. You can turn link previews off completely.
- **Links that point straight to a picture or GIF**, and GIF links from Tenor, Giphy, Klipy and Imgur, are shown by loading them straight from that site, also in encrypted rooms. That site sees your IP address. Turning link previews off stops this too.
- **Klipy GIF search** only works after you add your own Klipy key. Your searches, and which GIF you send, then go to Klipy.
- **Links you open** go to your browser or to the app that handles them.

## What stays on your device

Your encryption keys, your recovery key and your login stay on your device, in its secure key store. Cached messages and media stay in the app's own storage and are deleted when you log out or delete the app.

## Your account

You can deactivate your Matrix account in Kith under Settings, Account. Your homeserver then deletes or keeps your data according to its own rules.

## Contact

Questions about this policy go to the issue tracker at https://github.com/alessiodam/kith/issues.
