import 'package:tolk/src/rust/api/history.dart';

/// Stands in for the Rust controller: `view()` returns [current], which a test changes as the
/// history would.
class FakeHistoryController implements HistoryController {
  FakeHistoryController(this.current);

  /// What `view()` returns.
  HistoryView current;

  /// What `refresh()` reads: a test sets it to what the history holds by then.
  HistoryView? next;

  /// `refresh`, `clear` and `dispose`, in the order they happened.
  final List<String> events = [];

  @override
  bool refresh() {
    events.add('refresh');
    return _show(next ?? current);
  }

  @override
  bool clear() {
    events.add('clear');
    return _show(const HistoryView.listed(items: []));
  }

  @override
  HistoryView view() => current;

  bool _show(HistoryView view) {
    final changed = view != current;
    current = view;
    return changed;
  }

  @override
  void dispose() {
    events.add('dispose');
  }

  @override
  bool get isDisposed => events.contains('dispose');
}
