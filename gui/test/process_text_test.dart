import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tolk/process_text.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  const channel = MethodChannel('io.github.lumpsoid.tolk/process_text');
  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;

  /// Answers `pending` with [pending] and counts the calls.
  late int asked;
  void startedWith(String? pending) {
    asked = 0;
    messenger.setMockMethodCallHandler(channel, (call) async {
      if (call.method != 'pending') return null;
      asked++;
      return pending;
    });
  }

  /// Sends `lookup` as the activity does when text is selected while the app runs.
  Future<void> select(String text) => messenger.handlePlatformMessage(
    channel.name,
    channel.codec.encodeMethodCall(MethodCall('lookup', text)),
    (_) {},
  );

  tearDown(() => messenger.setMockMethodCallHandler(channel, null));

  test('the text the app was started with comes first', () async {
    startedWith('dog');
    final texts = <String>[];
    processText().listen(texts.add);
    await pumpEventQueue();
    await select('cat');
    await pumpEventQueue();
    expect(asked, 1);
    expect(texts, ['dog', 'cat']);
  });

  test('started from the launcher, only selections come', () async {
    startedWith(null);
    final texts = <String>[];
    processText().listen(texts.add);
    await pumpEventQueue();
    await select('cat');
    await pumpEventQueue();
    expect(texts, ['cat']);
  });

  test('a selection before the start text arrives wins over it', () async {
    startedWith('dog');
    final texts = <String>[];
    processText().listen(texts.add);
    await select('cat');
    await pumpEventQueue();
    expect(texts, ['cat']);
  });
}
