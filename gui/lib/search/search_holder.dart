import 'dart:async';

import 'package:flutter/foundation.dart';

import '../src/rust/api/search.dart';

/// The search screen's state, held by Rust: what is typed goes to the controller, and the view
/// is pulled from it after a query that changed it and after each ping.
class SearchHolder extends ChangeNotifier {
  /// Subscribes before the first pull: Rust pings only a listener that exists, so packs opened
  /// between the pull and the subscription would be missed.
  SearchHolder([SearchController? controller])
    : _controller = controller ?? SearchController() {
    _changes = _controller.changes().listen((_) => _pull());
    _view = _controller.view();
  }

  final SearchController _controller;
  late final StreamSubscription<void> _changes;
  late SearchView _view;

  SearchView get view => _view;

  void submit(String query) {
    if (_controller.submit(query: query)) _pull();
  }

  /// Pulls the view and notifies. Rust says when a query changed it, and pings when the packs
  /// are opened again, so there is no comparison to make here.
  void _pull() {
    _view = _controller.view();
    notifyListeners();
  }

  @override
  void dispose() {
    unawaited(_changes.cancel());
    _controller.close();
    _controller.dispose();
    super.dispose();
  }
}
