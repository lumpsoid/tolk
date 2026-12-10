import 'dart:async';

import 'package:tolk/src/rust/api/search.dart';

/// Stands in for the Rust controller. A test sets [current] (what `view()` returns), calls
/// [ping] for packs opened, and reads what the holder sent.
class FakeSearchController implements SearchController {
  /// What `view()` returns.
  SearchView current = const SearchView(
    query: '',
    results: SearchResults.opening(),
  );

  /// Every query the holder sent.
  final List<String> queries = [];

  /// What `view()` returns after a query: [current], unless a test answers it.
  SearchResults Function(String query)? answer;

  /// `listen`, `cancel`, `view`, `close` and `dispose`, in the order they happened.
  final List<String> events = [];

  // Synchronous, so a ping reaches the holder before the test pumps a frame.
  late final _changes = StreamController<void>.broadcast(
    sync: true,
    onListen: () => events.add('listen'),
    onCancel: () => events.add('cancel'),
  );

  void ping() => _changes.add(null);

  @override
  Stream<void> changes() => _changes.stream;

  @override
  bool submit({required String query}) {
    queries.add(query);
    if (answer case final answer?) {
      current = SearchView(query: query, results: answer(query));
    }
    return true;
  }

  @override
  SearchView view() {
    events.add('view');
    return current;
  }

  @override
  void close() {
    events.add('close');
  }

  @override
  void dispose() {
    events.add('dispose');
  }

  @override
  bool get isDisposed => events.contains('dispose');
}
