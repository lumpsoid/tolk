import 'dart:async';

import 'package:flutter/services.dart';

/// Text selected in another app and sent to Tolk from its text selection menu (Android's
/// Process text): the text the app was started with, then each one sent while it runs.
Stream<String> processText() {
  const channel = MethodChannel('io.github.lumpsoid.tolk/process_text');
  final texts = StreamController<String>();
  // A text sent while the one the app was started with is on its way is the newer one.
  var sent = false;
  channel.setMethodCallHandler((call) async {
    if (call.method == 'lookup' && call.arguments is String) {
      sent = true;
      texts.add(call.arguments as String);
    }
  });
  unawaited(
    channel.invokeMethod<String>('pending').then((text) {
      if (text != null && !sent) texts.add(text);
    }),
  );
  return texts.stream;
}
