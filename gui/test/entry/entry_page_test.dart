import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tolk/entry/entry_page.dart';
import 'package:tolk/src/rust/api/entry.dart';

import 'fake_entry_controller.dart';

void main() {
  /// The controllers made, by entry, and what each pack-and-entry asked for.
  late Map<int, FakeEntryController> fakes;
  late List<(String, int)> opened;

  setUp(() {
    fakes = {};
    opened = [];
  });

  EntryController create({required String pack, required int entry}) {
    opened.add((pack, entry));
    return fakes[entry]!;
  }

  Future<void> pump(WidgetTester tester, String pack, int entry) =>
      tester.pumpWidget(
        MaterialApp(
          home: EntryPage(
            open: () => create(pack: pack, entry: entry),
            createEntry: create,
          ),
        ),
      );

  EntrySource source(String title, String source) => EntrySource(
    title: title,
    source: source,
    sourceVersion: '2026-12-01',
    license: 'CC BY-SA 4.0',
    attribution: 'Wiktionary contributors',
  );

  EntrySense sense(
    String gloss, {
    String? context,
    List<String> labels = const [],
    List<EntryExample> examples = const [],
    EntryLink? see,
  }) => EntrySense(
    context: context,
    gloss: gloss,
    labels: labels,
    examples: examples,
    see: see,
  );

  EntryContent shown({
    required String pack,
    required String headword,
    String? partOfSpeech = 'noun',
    List<EntryPronunciation> pronunciations = const [],
    required List<EntrySense> senses,
    List<EntryForm> forms = const [],
    List<RelatedGroup> related = const [],
    String? etymology,
    required EntrySource source,
  }) => EntryContent.shown(
    entry: EntryView(
      pack: pack,
      headword: headword,
      partOfSpeech: partOfSpeech,
      pronunciations: pronunciations,
      senses: senses,
      forms: forms,
      related: related,
      etymology: etymology,
      source: source,
    ),
  );

  testWidgets('an English entry shows its sounds, senses and related words', (
    tester,
  ) async {
    fakes[1] = FakeEntryController(
      shown(
        pack: 'kaikki-en-en',
        headword: 'dog',
        pronunciations: const [
          EntryPronunciation(ipa: '/dɒɡ/', labels: ['UK']),
          EntryPronunciation(ipa: '/dɔɡ/', labels: ['US']),
        ],
        senses: [
          sense(
            'A mammal, Canis familiaris.',
            examples: const [EntryExample(text: 'The dog barked.')],
          ),
          sense('A dull, unattractive girl.', labels: ['slang', 'derogatory']),
        ],
        related: const [
          RelatedGroup(
            relation: EntryRelation.synonym,
            links: [
              EntryLink(headword: 'hound', entry: 7),
              EntryLink(headword: 'pooch'),
            ],
          ),
        ],
        etymology: 'From Middle English dogge.',
        source: source('English', 'kaikki.org, English Wiktionary'),
      ),
    );
    fakes[7] = FakeEntryController(
      shown(
        pack: 'kaikki-en-en',
        headword: 'hound',
        senses: [sense('A dog used for hunting.')],
        source: source('English', 'kaikki.org, English Wiktionary'),
      ),
    );
    await pump(tester, 'kaikki-en-en', 1);

    expect(find.text('dog'), findsNWidgets(2));
    expect(find.text('/dɒɡ/ (UK)'), findsOneWidget);
    expect(find.text('/dɔɡ/ (US)'), findsOneWidget);
    expect(find.text('1.'), findsOneWidget);
    expect(find.text('A mammal, Canis familiaris.'), findsOneWidget);
    expect(find.text('The dog barked.'), findsOneWidget);
    expect(find.text('slang, derogatory'), findsOneWidget);
    expect(find.text('Synonyms'), findsOneWidget);
    expect(find.text('From Middle English dogge.'), findsOneWidget);

    // pooch is not in the pack: shown, but leads nowhere.
    expect(find.widgetWithText(Chip, 'pooch'), findsOneWidget);
    await tester.tap(find.widgetWithText(ActionChip, 'hound'));
    await tester.pumpAndSettle();
    expect(opened, [('kaikki-en-en', 1), ('kaikki-en-en', 7)]);
    expect(find.text('A dog used for hunting.'), findsOneWidget);
  });

  testWidgets('a Russian entry shows its stress, forms and where it is from', (
    tester,
  ) async {
    fakes[3] = FakeEntryController(
      shown(
        pack: 'kaikki-ru-en',
        headword: 'соба́ка',
        pronunciations: const [
          EntryPronunciation(ipa: '[sɐˈbakə]', labels: []),
        ],
        senses: [
          sense(
            'dog',
            examples: const [
              EntryExample(
                text: 'Соба́ка ла́ет.',
                translation: 'The dog barks.',
              ),
            ],
          ),
          sense('cur', context: 'figuratively', labels: ['colloquial']),
        ],
        forms: const [
          EntryForm(text: 'соба́ки', labels: ['genitive', 'singular']),
          EntryForm(text: 'соба́кой', labels: ['instrumental', 'singular']),
        ],
        source: source('Russian-English', 'kaikki.org, English Wiktionary'),
      ),
    );
    await pump(tester, 'kaikki-ru-en', 3);

    expect(find.text('соба́ка'), findsNWidgets(2));
    expect(find.text('[sɐˈbakə]'), findsOneWidget);
    expect(find.text('Соба́ка ла́ет.'), findsOneWidget);
    expect(find.text('The dog barks.'), findsOneWidget);
    expect(find.text('figuratively'), findsOneWidget);
    expect(find.text('colloquial'), findsOneWidget);
    expect(find.text('Forms'), findsOneWidget);
    expect(find.text('соба́кой'), findsOneWidget);
    expect(find.text('instrumental, singular'), findsOneWidget);
    expect(
      find.text(
        'Russian-English, from kaikki.org, English Wiktionary, 2026-12-01',
      ),
      findsOneWidget,
    );
    expect(find.text('CC BY-SA 4.0. Wiktionary contributors'), findsOneWidget);
  });

  testWidgets('a form of a word links to the word', (tester) async {
    fakes[4] = FakeEntryController(
      shown(
        pack: 'kaikki-ru-en',
        headword: 'соба́ки',
        senses: [
          sense(
            'genitive singular',
            context: 'inflection of соба́ка',
            see: const EntryLink(headword: 'соба́ка', entry: 3),
          ),
        ],
        source: source('Russian-English', 'kaikki.org, English Wiktionary'),
      ),
    );
    fakes[3] = FakeEntryController(
      shown(
        pack: 'kaikki-ru-en',
        headword: 'соба́ка',
        senses: [sense('dog')],
        source: source('Russian-English', 'kaikki.org, English Wiktionary'),
      ),
    );
    await pump(tester, 'kaikki-ru-en', 4);
    await tester.tap(find.widgetWithText(ActionChip, 'соба́ка'));
    await tester.pumpAndSettle();
    expect(opened.last, ('kaikki-ru-en', 3));
    expect(find.text('dog'), findsOneWidget);
  });

  testWidgets('a Serbian entry shows its other script among its forms', (
    tester,
  ) async {
    fakes[5] = FakeEntryController(
      shown(
        pack: 'kaikki-sh-en',
        headword: 'пас',
        pronunciations: const [EntryPronunciation(ipa: '/pâs/', labels: [])],
        senses: [sense('dog')],
        forms: const [
          EntryForm(text: 'pas', labels: ['Latin']),
          EntryForm(text: 'пса', labels: ['genitive', 'singular']),
        ],
        source: source(
          'Serbo-Croatian-English',
          'kaikki.org, English Wiktionary',
        ),
      ),
    );
    await pump(tester, 'kaikki-sh-en', 5);

    expect(find.text('пас'), findsNWidgets(2));
    expect(find.text('/pâs/'), findsOneWidget);
    expect(find.text('pas'), findsOneWidget);
    expect(find.text('Latin'), findsOneWidget);
    expect(
      find.text(
        'Serbo-Croatian-English, from kaikki.org, English Wiktionary, '
        '2026-12-01',
      ),
      findsOneWidget,
    );
  });

  testWidgets('the controller is let go once the entry is read', (
    tester,
  ) async {
    fakes[1] = FakeEntryController(
      shown(
        pack: 'kaikki-en-en',
        headword: 'dog',
        senses: [sense('dog')],
        source: source('English', 'kaikki.org'),
      ),
    );
    await pump(tester, 'kaikki-en-en', 1);
    expect(fakes[1]!.events, ['view', 'dispose']);
  });

  testWidgets('an entry that is gone says so', (tester) async {
    fakes[1] = FakeEntryController(const EntryContent.missing());
    await pump(tester, 'kaikki-en-en', 1);
    expect(find.textContaining('no longer there'), findsOneWidget);
  });

  testWidgets('an entry that cannot be read says why', (tester) async {
    fakes[1] = FakeEntryController(
      const EntryContent.failed(message: 'damaged'),
    );
    await pump(tester, 'kaikki-en-en', 1);
    expect(find.text('The entry could not be read: damaged'), findsOneWidget);
  });

  testWidgets('a library that could not be opened says so', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: EntryPage(
          open: () => throw 'no disk',
          createEntry: ({required pack, required entry}) => throw 'no disk',
        ),
      ),
    );
    expect(
      find.text('The dictionaries could not be opened: no disk'),
      findsOneWidget,
    );
  });
}
