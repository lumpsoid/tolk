import 'dart:async';

import 'package:tolk/src/rust/api/packs.dart';

/// Stands in for the Rust controller. A test sets [current] (what `view()` returns), calls
/// [ping] for a change, and reads what the holder sent.
class FakePacksController implements PacksController {
  /// What `view()` returns.
  PacksView current = const PacksView(
    catalog: CatalogStatus.loading(),
    packs: [],
  );

  /// Every intent the holder sent, as `<intent> <id>` (`refresh` has no id).
  final List<String> intents = [];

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
  bool refresh() {
    intents.add('refresh');
    return true;
  }

  @override
  bool install({required String id}) {
    intents.add('install $id');
    return true;
  }

  @override
  bool cancel({required String id}) {
    intents.add('cancel $id');
    return true;
  }

  @override
  bool remove({required String id}) {
    intents.add('remove $id');
    return true;
  }

  @override
  void close() {
    events.add('close');
  }

  /// A copy each time, as frb decodes a fresh view on each pull.
  @override
  PacksView view() {
    events.add('view');
    return PacksView(catalog: current.catalog, packs: [...current.packs]);
  }

  @override
  void dispose() {
    events.add('dispose');
  }

  @override
  bool get isDisposed => events.contains('dispose');
}
