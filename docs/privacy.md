# Privacy

Kith is a Matrix client. It has no ads, no analytics and no tracking. We run two servers for it: the [push server](#push-notifications) for Android, and one for [problem reports](#problem-reports), which only gets something if you agree.

## What leaves your device

- **Your homeserver** gets everything a Matrix account needs: your login, your messages, your files, your contacts and your settings that sync. Messages in encrypted rooms are encrypted on your device before they leave it. Your homeserver's own privacy policy applies to what it stores.
- **Files you send directly** go from device to device, encrypted. Both devices see each other's IP address after the file is accepted, unless you hide yours in the settings. If the devices can't reach each other, the encrypted file goes through the relay of your homeserver.
- **Calls** normally go through the call server your homeserver names. The operator of that server sees your IP address, other people in the call don't. If your homeserver has no call server, a one-to-one call connects both devices directly, and each sees the IP address of the other. To avoid that, turn on **In calls** under **Settings**, **Privacy**, **Hide my IP address**. The call then takes a detour, so expect more delay, and worse sound and video if the relay is far away or busy.
- **Push notifications** on Android go through our push server and Google. They never contain your messages. [More below](#push-notifications).
- **Link previews** are made by your homeserver. In encrypted rooms this is off unless you turn it on in the settings. You can turn link previews off completely.
- **Links that point straight to a picture or GIF**, and GIF links from Tenor, Giphy, Klipy and Imgur, are shown by loading them straight from that site, also in encrypted rooms. That site sees your IP address. Turning link previews off stops this too.
- **Klipy GIF search** only works after you add your own Klipy key. Your searches, and which GIF you send, then go to Klipy.
- **Problem reports** go to our own server, only if you agree. [More below](#problem-reports).
- **Update checks** ask GitHub once a day for a new version. GitHub sees your IP address.
- **The download buttons on this website** ask GitHub for the newest version. GitHub also hosts this website and sees your IP address.
- **Links you open** go to your browser or to the app that handles them.

## Push notifications

While Kith is closed, messages and calls reach your Android phone through Google's push service, Firebase Cloud Messaging. For each notification, your homeserver tells our push server at `kith-push.alessiodam.dev`, which passes it on to Google. Google then wakes Kith, and Kith gets the message itself straight from your homeserver.

**What our push server and Google get:** the push token that Google gave your phone, the ID of the room, the ID of the message and the number of unread messages. Kith asks your homeserver to leave out everything else, so the text and the sender are not included. Google also sees the IP address of your phone, and [its own privacy policy](https://policies.google.com/privacy) applies.

**What our push server keeps:** it has no database and does not store notifications. Its logs hold the time of each request, the IP address of the homeserver that sent it, and errors. New entries replace the oldest ones.

**How to turn it off:** open Settings, Notifications and turn off "While Kith is closed". Messages and calls then only arrive while Kith is open.

Kith on computers and on iOS does not use push notifications, and neither does an Android app you build without your own Firebase settings.

## Problem reports

When you open Kith for the first time, it asks if it may send anonymous reports when something goes wrong. They help the development of Kith by a LOT, because without them nobody knows what went wrong. Until you say yes, Kith neither stores nor sends any.

**When Kith makes a report:** when it crashes, when it freezes, when the system closes it because it uses too much memory, and when it can't do something for a reason it doesn't know. Common cases, like no connection or a homeserver that refuses something, make no report.

**What a report contains:**

- what Kith tried to do, like "join the call", the kind of error and the place in the code
- after a crash, the names of the functions that led there
- the version of Kith, its release channel and the commit it was built from
- your system, its version and the type of processor
- on a phone, its model
- on a computer, the graphics card and its driver, and on Linux also the distribution, the kernel version and the desktop
- the time and a random number for the report

**What it never contains:** your messages, names, rooms, files, account, homeserver or an ID of your device. The text of an error can hold such details, so it is left out unless it is a fixed sentence from the code. Kith never sends the contents of its memory.

**Where it goes:** to `kith-glitches.alessiodam.dev`, where we run [GlitchTip](https://glitchtip.com), an open source tool, ourselves. Our server does not store your IP address, and it deletes reports after 30 days. The connection goes through Cloudflare, which can see your IP address and the report. [Its own privacy policy](https://www.cloudflare.com/privacypolicy/) applies.

**When it is sent:** right away, or the next time Kith starts after a crash. The report is then deleted from your device.

**How crashes are found:** some crashes end Kith before it can write anything. Your system keeps its own record of those, and Kith reads the one about itself at the next start. It only takes the functions and the kind of crash from it.

**How to turn it off:** open **Settings**, **Privacy** and turn off **Send anonymous problem reports**. Reports that were not sent yet are deleted right away.

## What stays on your device

Your encryption keys, your recovery key and your login stay on your device, in its secure key store. Cached messages and media stay in the app's own storage and are deleted when you log out or delete the app.

## Your account

You can deactivate your Matrix account in Kith under Settings, Account. Your homeserver then deletes or keeps your data according to its own rules.

## Contact

Questions about this policy go to the issue tracker at https://github.com/alessiodam/kith/issues.
