import 'package:flutter/material.dart';

import '../entry/entry_page.dart';
import '../src/rust/api/entry.dart';
import '../src/rust/api/history.dart';

/// Makes an entry screen's controller for the history's visit `visit`.
typedef CreateVisited = EntryController Function({required int visit});

/// The entries opened on this device, the latest first.
class HistoryPage extends StatefulWidget {
  const HistoryPage({
    this.createHistory = HistoryController.new,
    this.createVisited = EntryController.visited,
    this.createEntry = EntryController.new,
    super.key,
  });

  /// Makes the screen's controller. The page disposes it when it goes. It throws when the
  /// history could not be opened at startup.
  final HistoryController Function() createHistory;

  /// Makes the controller of an entry opened from the list.
  final CreateVisited createVisited;

  /// Makes the controller of an entry a link leads to, for [EntryPage].
  final CreateEntry createEntry;

  @override
  State<HistoryPage> createState() => _HistoryPageState();
}

class _HistoryPageState extends State<HistoryPage> {
  /// Null when the history could not be opened, and [_failure] says why.
  HistoryController? _history;
  HistoryView? _view;
  String? _failure;

  @override
  void initState() {
    super.initState();
    try {
      final history = widget.createHistory();
      _history = history;
      _view = history.view();
    } catch (error) {
      _failure = '$error';
    }
  }

  @override
  void dispose() {
    _history?.dispose();
    super.dispose();
  }

  /// Runs an intent and pulls the view if it changed.
  void _tell(bool Function(HistoryController history) intent) {
    final history = _history;
    if (history != null && intent(history)) {
      setState(() => _view = history.view());
    }
  }

  /// Opens the entry; back here, it has moved to the top.
  Future<void> _open(HistoryItem item) async {
    await Navigator.of(context).push(
      MaterialPageRoute<void>(
        builder: (_) => EntryPage(
          open: () => widget.createVisited(visit: item.visit),
          createEntry: widget.createEntry,
        ),
      ),
    );
    if (mounted) _tell((history) => history.refresh());
  }

  Future<void> _clear() async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Clear history?'),
        content: const Text('Every entry you opened is forgotten.'),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: const Text('Cancel'),
          ),
          TextButton(
            onPressed: () => Navigator.of(context).pop(true),
            child: const Text('Clear'),
          ),
        ],
      ),
    );
    if (confirmed == true && mounted) _tell((history) => history.clear());
  }

  @override
  Widget build(BuildContext context) {
    final view = _view;
    return Scaffold(
      appBar: AppBar(
        title: const Text('History'),
        actions: [
          if (view case HistoryView_Listed(:final items) when items.isNotEmpty)
            IconButton(
              tooltip: 'Clear history',
              icon: const Icon(Icons.delete_sweep_outlined),
              onPressed: _clear,
            ),
        ],
      ),
      body: switch (view) {
        null => _Note('The history could not be opened: $_failure'),
        HistoryView_Listed(:final items) when items.isEmpty => const _Note(
          'Entries you open are listed here.',
        ),
        HistoryView_Listed(:final items) => ListView.builder(
          itemCount: items.length,
          itemBuilder: (context, index) =>
              _ItemTile(item: items[index], onTap: () => _open(items[index])),
        ),
        HistoryView_Failed(:final message) => _Note(
          'The history could not be read: $message',
        ),
      },
    );
  }
}

class _ItemTile extends StatelessWidget {
  const _ItemTile({required this.item, required this.onTap});

  final HistoryItem item;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return ListTile(
      onTap: onTap,
      title: Text(item.headword),
      subtitle: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          if (item.summary case final summary?)
            Text(summary, maxLines: 2, overflow: TextOverflow.ellipsis),
          if (item.partOfSpeech case final partOfSpeech?)
            Text(
              partOfSpeech,
              style: theme.textTheme.bodySmall?.copyWith(
                fontStyle: FontStyle.italic,
              ),
            ),
        ],
      ),
      trailing: Text(
        '${item.headwordLanguage} → ${item.glossLanguage}',
        style: theme.textTheme.labelSmall,
      ),
    );
  }
}

class _Note extends StatelessWidget {
  const _Note(this.text);

  final String text;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Text(text, textAlign: TextAlign.center),
      ),
    );
  }
}
