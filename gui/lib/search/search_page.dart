import 'dart:async';

import 'package:flutter/material.dart';

import '../entry/entry_page.dart';
import '../history/history_page.dart';
import '../packs/packs_holder.dart';
import '../packs/packs_page.dart';
import '../src/rust/api/entry.dart';
import '../src/rust/api/history.dart';
import '../src/rust/api/search.dart';
import 'search_holder.dart';

/// The app's home: a word typed, looked up in every installed dictionary as it is typed.
class SearchPage extends StatefulWidget {
  const SearchPage({
    required this.version,
    this.createSearch = SearchHolder.new,
    this.createPacks = PacksHolder.new,
    this.createEntry = EntryController.new,
    this.createHistory = HistoryController.new,
    this.createVisited = EntryController.visited,
    this.lookups = const Stream.empty(),
    super.key,
  });

  /// The core's version, shown while nothing is typed.
  final String version;

  /// Makes the screen's state. The page disposes it when it goes. It throws when the pack
  /// library could not be opened at startup.
  final SearchHolder Function() createSearch;

  /// Makes the dictionaries screen's state, for [PacksPage].
  final PacksHolder Function() createPacks;

  /// Makes an entry screen's controller, for [EntryPage].
  final CreateEntry createEntry;

  /// Makes the history screen's controller, for [HistoryPage].
  final HistoryController Function() createHistory;

  /// Makes the controller of an entry opened from the history, for [HistoryPage].
  final CreateVisited createVisited;

  /// Text sent from elsewhere to look up (another app's text selection menu): each comes back
  /// to this screen, typed in, and searched.
  final Stream<String> lookups;

  @override
  State<SearchPage> createState() => _SearchPageState();
}

class _SearchPageState extends State<SearchPage> {
  /// Null when the library could not be opened, and [_failure] says why.
  SearchHolder? _search;
  String? _failure;
  final _query = TextEditingController();
  late final StreamSubscription<String> _lookups;

  @override
  void initState() {
    super.initState();
    try {
      _search = widget.createSearch();
    } catch (error) {
      _failure = '$error';
    }
    _lookups = widget.lookups.listen(_lookUp);
  }

  @override
  void dispose() {
    unawaited(_lookups.cancel());
    _query.dispose();
    _search?.dispose();
    super.dispose();
  }

  /// Comes back to this screen with `text` typed in, and searches it.
  void _lookUp(String text) {
    Navigator.of(context).popUntil((route) => route.isFirst);
    _query.value = TextEditingValue(
      text: text,
      selection: TextSelection.collapsed(offset: text.length),
    );
    _search?.submit(text);
  }

  void _openPacks() => Navigator.of(context).push(
    MaterialPageRoute<void>(
      builder: (_) => PacksPage(createPacks: widget.createPacks),
    ),
  );

  void _openHistory() => Navigator.of(context).push(
    MaterialPageRoute<void>(
      builder: (_) => HistoryPage(
        createHistory: widget.createHistory,
        createVisited: widget.createVisited,
        createEntry: widget.createEntry,
      ),
    ),
  );

  void _openEntry(SearchHit hit) => Navigator.of(context).push(
    MaterialPageRoute<void>(
      builder: (_) => EntryPage(
        open: () => widget.createEntry(pack: hit.pack, entry: hit.entry),
        createEntry: widget.createEntry,
      ),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final search = _search;
    return Scaffold(
      appBar: AppBar(
        title: TextField(
          controller: _query,
          autofocus: true,
          enabled: search != null,
          onChanged: search?.submit,
          textInputAction: TextInputAction.search,
          decoration: const InputDecoration(
            hintText: 'Look up a word',
            border: InputBorder.none,
          ),
        ),
        actions: [
          IconButton(
            tooltip: 'History',
            icon: const Icon(Icons.history),
            onPressed: _openHistory,
          ),
          IconButton(
            tooltip: 'Dictionaries',
            icon: const Icon(Icons.library_books_outlined),
            onPressed: _openPacks,
          ),
        ],
      ),
      body: search == null
          ? _Note('The dictionaries could not be opened: $_failure')
          : ListenableBuilder(
              listenable: search,
              builder: (context, _) => switch (search.view.results) {
                SearchResults_Opening() => const LinearProgressIndicator(),
                SearchResults_NoPacks() => _Note(
                  'No dictionaries yet.',
                  action: FilledButton(
                    onPressed: _openPacks,
                    child: const Text('Get dictionaries'),
                  ),
                ),
                SearchResults_Idle() => _Note(
                  'Type a word to look it up.\n\nTolk ${widget.version}',
                ),
                SearchResults_Found(:final hits) when hits.isEmpty => _Note(
                  'Nothing found for “${search.view.query}”.',
                ),
                SearchResults_Found(:final hits) => ListView.builder(
                  itemCount: hits.length,
                  itemBuilder: (context, index) => _HitTile(
                    hit: hits[index],
                    onTap: () => _openEntry(hits[index]),
                  ),
                ),
                SearchResults_Failed(:final message) => _Note(
                  'The search failed: $message',
                ),
              },
            ),
    );
  }
}

class _HitTile extends StatelessWidget {
  const _HitTile({required this.hit, required this.onTap});

  final SearchHit hit;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final how = switch (hit.kind) {
      HitKind.form => 'a form of it',
      HitKind.fuzzy => 'spelled alike',
      HitKind.exact || HitKind.folded || HitKind.prefix => null,
    };
    final details = [?hit.partOfSpeech, ?how].join(' · ');
    return ListTile(
      onTap: onTap,
      title: Text(hit.headword),
      subtitle: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          if (hit.summary case final summary?)
            Text(summary, maxLines: 2, overflow: TextOverflow.ellipsis),
          if (details.isNotEmpty)
            Text(
              details,
              style: theme.textTheme.bodySmall?.copyWith(
                fontStyle: FontStyle.italic,
              ),
            ),
        ],
      ),
      trailing: Text(
        '${hit.headwordLanguage} → ${hit.glossLanguage}',
        style: theme.textTheme.labelSmall,
      ),
    );
  }
}

class _Note extends StatelessWidget {
  const _Note(this.text, {this.action});

  final String text;
  final Widget? action;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(text, textAlign: TextAlign.center),
            if (action case final action?)
              Padding(padding: const EdgeInsets.only(top: 16), child: action),
          ],
        ),
      ),
    );
  }
}
