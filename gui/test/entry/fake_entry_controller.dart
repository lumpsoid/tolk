import 'package:tolk/src/rust/api/entry.dart';

/// Stands in for the Rust controller: `view()` returns [content].
class FakeEntryController implements EntryController {
  FakeEntryController(this.content);

  final EntryContent content;

  /// `view` and `dispose`, in the order they happened.
  final List<String> events = [];

  @override
  EntryContent view() {
    events.add('view');
    return content;
  }

  @override
  void dispose() {
    events.add('dispose');
  }

  @override
  bool get isDisposed => events.contains('dispose');
}
