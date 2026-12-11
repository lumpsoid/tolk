package io.github.lumpsoid.tolk

import android.content.Intent
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

/**
 * The app, also offered in other apps' text selection menu ("Tolk"): the selected text is handed
 * to Dart to look up. Dart takes the text the app was started with once it runs (`pending`);
 * text selected while the app runs is sent to it (`lookup`).
 */
class MainActivity : FlutterActivity() {
    private var channel: MethodChannel? = null

    /** Text the app was started with, until Dart takes it. */
    private var pending: String? = null

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        pending = selected(intent)
        channel =
            MethodChannel(flutterEngine.dartExecutor.binaryMessenger, CHANNEL).apply {
                setMethodCallHandler { call, result ->
                    when (call.method) {
                        "pending" -> {
                            result.success(pending)
                            pending = null
                        }
                        else -> result.notImplemented()
                    }
                }
            }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        val text = selected(intent) ?: return
        channel?.invokeMethod("lookup", text)
    }

    /** The text another app's selection menu sent, if that is what `intent` is. */
    private fun selected(intent: Intent?): String? {
        if (intent?.action != Intent.ACTION_PROCESS_TEXT) return null
        return intent.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString()
    }

    private companion object {
        const val CHANNEL = "io.github.lumpsoid.tolk/process_text"
    }
}
