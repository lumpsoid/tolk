import 'dart:async';

import 'package:flutter/foundation.dart';

import '../src/rust/api/packs.dart';

/// The packs screen's state, held by Rust: intents go to the controller, and the view is pulled
/// from it after an intent that changed it and after each ping.
class PacksHolder extends ChangeNotifier {
  /// Subscribes before the first pull: Rust pings only a listener that exists, so a change
  /// landing between the pull and the subscription would be lost.
  PacksHolder([PacksController? controller])
    : _controller = controller ?? PacksController() {
    _changes = _controller.changes().listen((_) => _pull());
    _view = _controller.view();
  }

  final PacksController _controller;
  late final StreamSubscription<void> _changes;
  late PacksView _view;

  PacksView get view => _view;

  /// Sent whatever the view: Rust ignores it while a fetch is under way.
  void refresh() {
    if (_controller.refresh()) _pull();
  }

  void install(String id) {
    if (_controller.install(id: id)) _pull();
  }

  void cancel(String id) {
    if (_controller.cancel(id: id)) _pull();
  }

  void remove(String id) {
    if (_controller.remove(id: id)) _pull();
  }

  /// Pulls the view and notifies. Rust says when an intent changed it, and pings when work in
  /// the background changes it, so there is no comparison to make here.
  void _pull() {
    _view = _controller.view();
    notifyListeners();
  }

  @override
  void dispose() {
    // Stop the pings before the controller goes. Downloads go on in Rust.
    unawaited(_changes.cancel());
    _controller.close();
    _controller.dispose();
    super.dispose();
  }
}
