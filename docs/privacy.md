# Privacy

Kith is a Matrix client. It has no ads, no analytics and no tracking. The only server we run for it is the [push server](#push-notifications) for Android.

## What leaves your device

- **Your homeserver** gets everything a Matrix account needs: your login, your messages, your files, your contacts and your settings that sync. Messages in encrypted rooms are encrypted on your device before they leave it. Your homeserver's own privacy policy applies to what it stores.
- **Calls** go through the call server your homeserver names.
- **Push notifications** on Android go through our push server and Google. They never contain your messages. [More below](#push-notifications).
- **Link previews** are made by your homeserver. In encrypted rooms this is off unless you turn it on in the settings. You can turn link previews off completely.
- **Links that point straight to a picture or GIF**, and GIF links from Tenor, Giphy, Klipy and Imgur, are shown by loading them straight from that site, also in encrypted rooms. That site sees your IP address. Turning link previews off stops this too.
- **Klipy GIF search** only works after you add your own Klipy key. Your searches, and which GIF you send, then go to Klipy.
- **Update checks** ask GitHub once a day for a new version. GitHub sees your IP address.
- **The download buttons on this website** ask GitHub for the newest version. GitHub also hosts this website and sees your IP address.
- **Links you open** go to your browser or to the app that handles them.

## Push notifications

While Kith is closed, messages and calls reach your Android phone through Google's push service, Firebase Cloud Messaging. For each notification, your homeserver tells our push server at `kith-push.alessiodam.dev`, which passes it on to Google. Google then wakes Kith, and Kith gets the message itself straight from your homeserver.

**What our push server and Google get:** the push token that Google gave your phone, the ID of the room, the ID of the message and the number of unread messages. Kith asks your homeserver to leave out everything else, so the text and the sender are not included. Google also sees the IP address of your phone, and [its own privacy policy](https://policies.google.com/privacy) applies.

**What our push server keeps:** it has no database and does not store notifications. Its logs hold the time of each request, the IP address of the homeserver that sent it, and errors. New entries replace the oldest ones.

**How to turn it off:** open Settings, Notifications and turn off "While Kith is closed". Messages and calls then only arrive while Kith is open.

Kith on computers and on iOS does not use push notifications, and neither does an Android app you build without your own Firebase settings.

## What stays on your device

Your encryption keys, your recovery key and your login stay on your device, in its secure key store. Cached messages and media stay in the app's own storage and are deleted when you log out or delete the app.

## Your account

You can deactivate your Matrix account in Kith under Settings, Account. Your homeserver then deletes or keeps your data according to its own rules.

## Contact

Questions about this policy go to the issue tracker at https://github.com/alessiodam/kith/issues.
