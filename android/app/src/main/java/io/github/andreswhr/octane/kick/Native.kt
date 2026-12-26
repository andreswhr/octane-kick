// Copied from octane-twitch android/app/src/main/java/io/github/andreswhr/octane/twitch/Native.kt @e7d80d9
// JNI bridge to `crates/ok-android` (`libok_android.so`).
package io.github.andreswhr.octane.kick

object Native {
    init {
        System.loadLibrary("ok_android")
    }

    external fun onSurfaceCreated(
        activity: MainActivity,
        dataDir: String,
        paramsJson: String,
        locale: String,
        w: Int,
        h: Int,
    )

    external fun onSurfaceChanged(w: Int, h: Int)
    external fun onDrawFrame()
    external fun onBackgroundTick()
    external fun onSetMuted(muted: Boolean)
    external fun onDestroy()

    external fun onKey(code: Int, down: Boolean): Boolean
    external fun onText(text: String)
    external fun onVisible(visible: Boolean)

    external fun onMediaPlaying(loadId: Int)
    external fun onMediaPaused(loadId: Int)
    external fun onMediaBuffering(loadId: Int, buffering: Boolean)
    external fun onMediaClock(loadId: Int, posS: Double, durS: Double)
    external fun onMediaSize(loadId: Int, w: Int, h: Int, fps: Float)
    external fun onMediaSeekDone(loadId: Int)
    external fun onMediaEnded(loadId: Int)
    external fun onMediaFailed(loadId: Int, msg: String)
}
