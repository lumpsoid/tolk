import 'package:flutter/material.dart';

import '../src/rust/api/entry.dart';

/// Makes an entry screen's controller for `entry` of the pack `pack`.
typedef CreateEntry = EntryController Function({
  required String pack,
  required int entry,
});

/// One entry of one dictionary: its senses, forms and related words, and where it comes from.
class EntryPage extends StatefulWidget {
  const EntryPage({
    required this.open,
    this.createEntry = EntryController.new,
    super.key,
  });

  /// Makes the screen's controller, for the entry a search hit, a link or the history names. It
  /// throws when the pack library could not be opened at startup.
  final EntryController Function() open;

  /// Makes the controller of an entry a link leads to.
  final CreateEntry createEntry;

  @override
  State<EntryPage> createState() => _EntryPageState();
}

class _EntryPageState extends State<EntryPage> {
  /// Null when the library could not be opened, and [_failure] says why.
  EntryContent? _content;
  String? _failure;

  /// The view never changes once read, so the controller goes as soon as it is pulled.
  @override
  void initState() {
    super.initState();
    try {
      final controller = widget.open();
      _content = controller.view();
      controller.dispose();
    } catch (error) {
      _failure = '$error';
    }
  }

  /// Opens the entry a link leads to, in the same pack.
  void _open(String pack, int entry) => Navigator.of(context).push(
    MaterialPageRoute<void>(
      builder: (_) => EntryPage(
        open: () => widget.createEntry(pack: pack, entry: entry),
        createEntry: widget.createEntry,
      ),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final content = _content;
    return Scaffold(
      appBar: AppBar(
        title: Text(switch (content) {
          EntryContent_Shown(:final entry) => entry.headword,
          _ => '',
        }),
      ),
      body: switch (content) {
        null => _Note('The dictionaries could not be opened: $_failure'),
        EntryContent_Shown(:final entry) => _Entry(
          entry: entry,
          open: (id) => _open(entry.pack, id),
        ),
        EntryContent_Missing() => const _Note(
          'This entry is no longer there: its dictionary was removed or '
          'updated. Search for it again.',
        ),
        EntryContent_Failed(:final message) => _Note(
          'The entry could not be read: $message',
        ),
      },
    );
  }
}

class _Entry extends StatelessWidget {
  const _Entry({required this.entry, required this.open});

  final EntryView entry;
  final void Function(int entry) open;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final muted = theme.textTheme.bodyMedium?.copyWith(
      color: theme.colorScheme.onSurfaceVariant,
    );
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        SelectableText(entry.headword, style: theme.textTheme.headlineMedium),
        if (entry.partOfSpeech case final partOfSpeech?)
          Text(
            partOfSpeech,
            style: muted?.copyWith(fontStyle: FontStyle.italic),
          ),
        for (final pronunciation in entry.pronunciations)
          Text(
            [
              pronunciation.ipa,
              if (pronunciation.labels.isNotEmpty)
                '(${pronunciation.labels.join(', ')})',
            ].join(' '),
            style: muted,
          ),
        const SizedBox(height: 8),
        for (final (index, sense) in entry.senses.indexed)
          _Sense(number: index + 1, sense: sense, open: open),
        if (entry.forms.isNotEmpty) ...[
          _Heading('Forms'),
          _Forms(forms: entry.forms),
        ],
        for (final group in entry.related) ...[
          _Heading(switch (group.relation) {
            EntryRelation.synonym => 'Synonyms',
            EntryRelation.antonym => 'Antonyms',
            EntryRelation.derived => 'Derived words',
            EntryRelation.other => 'Related words',
          }),
          Wrap(
            spacing: 8,
            runSpacing: 4,
            children: [
              for (final link in group.links) _Link(link: link, open: open),
            ],
          ),
        ],
        if (entry.etymology case final etymology?) ...[
          _Heading('Etymology'),
          SelectableText(etymology),
        ],
        const Divider(height: 32),
        _Source(source: entry.source),
      ],
    );
  }
}

class _Sense extends StatelessWidget {
  const _Sense({required this.number, required this.sense, required this.open});

  final int number;
  final EntrySense sense;
  final void Function(int entry) open;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final muted = theme.textTheme.bodyMedium?.copyWith(
      color: theme.colorScheme.onSurfaceVariant,
    );
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 6),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(width: 28, child: Text('$number.')),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                if (sense.context case final context?)
                  Text(context, style: muted),
                if (sense.labels.isNotEmpty)
                  Text(
                    sense.labels.join(', '),
                    style: muted?.copyWith(fontStyle: FontStyle.italic),
                  ),
                SelectableText(sense.gloss),
                if (sense.see case final see?)
                  Align(
                    alignment: Alignment.centerLeft,
                    child: _Link(link: see, open: open),
                  ),
                for (final example in sense.examples)
                  Padding(
                    padding: const EdgeInsets.only(left: 12, top: 4),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        SelectableText(
                          example.text,
                          style: const TextStyle(fontStyle: FontStyle.italic),
                        ),
                        if (example.translation case final translation?)
                          SelectableText(translation, style: muted),
                      ],
                    ),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// A headword the entry points to: a button when the pack has it, plain text when not.
class _Link extends StatelessWidget {
  const _Link({required this.link, required this.open});

  final EntryLink link;
  final void Function(int entry) open;

  @override
  Widget build(BuildContext context) => switch (link.entry) {
    final entry? => ActionChip(
      label: Text(link.headword),
      onPressed: () => open(entry),
    ),
    null => Chip(label: Text(link.headword)),
  };
}

class _Forms extends StatelessWidget {
  const _Forms({required this.forms});

  final List<EntryForm> forms;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final muted = theme.textTheme.bodyMedium?.copyWith(
      color: theme.colorScheme.onSurfaceVariant,
    );
    return Table(
      columnWidths: const {0: IntrinsicColumnWidth(), 1: FlexColumnWidth()},
      children: [
        for (final form in forms)
          TableRow(
            children: [
              Padding(
                padding: const EdgeInsets.only(right: 16, bottom: 4),
                child: SelectableText(form.text),
              ),
              Text(form.labels.join(', '), style: muted),
            ],
          ),
      ],
    );
  }
}

class _Source extends StatelessWidget {
  const _Source({required this.source});

  final EntrySource source;

  @override
  Widget build(BuildContext context) {
    final style = Theme.of(context).textTheme.bodySmall;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          '${source.title}, from ${source.source}, ${source.sourceVersion}',
          style: style,
        ),
        Text('${source.license}. ${source.attribution}', style: style),
      ],
    );
  }
}

class _Heading extends StatelessWidget {
  const _Heading(this.text);

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(top: 16, bottom: 8),
    child: Text(text, style: Theme.of(context).textTheme.titleMedium),
  );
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
