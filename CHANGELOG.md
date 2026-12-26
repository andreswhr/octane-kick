# Changelog

Each release's webOS `.ipk` and Android TV `.apk` are attached to its GitHub Release. Versions follow [Semantic Versioning](https://semver.org).

## [Unreleased]

## [0.3.0]

- Android TV / Google TV support: the same native interface and Kick playback, using Media3/ExoPlayer for hardware video decoding (Android 6.0 / API 23+, armeabi-v7a APK).
- Fixed the player overlay's vertical focus order so Up and Down move top-to-bottom: Go Back, channel avatar and action buttons, then the playback bar.
- Settings › Updates now shows a notice without an install button on Android TV, where updates are installed from GitHub Releases.

## [0.2.0]

- Home and Browse draw much faster on older TVs: from under 30 to about 60 fps on a 2020 LG BX. By @galagus (#3).
- Leaving the app releases the video; coming back reconnects the live stream, or resumes a video where it was, still
  paused if it was paused. From Octane for Twitch, by @ryanspice.
- A broadcast still being recorded whose recording cannot be played now offers Watch Live. From Octane for Twitch, by
  @ryanspice.
- Home keeps your place when its rows refresh, a resting Magic Remote no longer takes the focus back, and the Unfollow
  box works with the pointer. From Octane for Twitch, by @ryanspice.
- A click while the Magic Remote's cursor is hidden only brings the player's controls back.
- First step for video on webOS 4, which has no exported window (libAcbAPI): untested in this app, and webOS 3 still
  cannot start it. From Octane for Twitch, by @ledocteurpeste.

## [0.1.0]

First release, ported from Octane for Twitch 0.5.0. No sign-in yet.

- Home with popular streams and a row in your language, Browse with categories, and Search (3 letters or more).
- Channel pages with their past broadcasts and clips; live streams, past broadcasts and clips play on the TV.
- Rewind a live stream while it is being recorded, and open a recording in progress from its card.
- Favorites, kept on the TV, with their live streams and latest broadcasts, and a watch history with Continue Watching.
- Live chat, read-only, with Kick emotes, emoji and badges; past broadcasts replay their chat.
- Mature content warning, off by default.
- English, Spanish (Spain), French and Russian.

## [0.0.1]

- Work in progress: the app's structure, ported from Octane for Twitch 0.5.0. Not released.
