import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tolk/history/history_page.dart';
import 'package:tolk/src/rust/api/entry.dart';
import 'package:tolk/src/rust/api/history.dart';

import '../entry/fake_entry_controller.dart';
import 'fake_history_controller.dart';

void main() {
  late FakeHistoryController fake;

  /// The visits the entry screens opened from the list asked for.
  late List<int> visited;

  setUp(() {
    visited = [];
  });

  HistoryItem item(int visit, String headword, String summary) => HistoryItem(
    visit: visit,
    headword: headword,
    headwordLanguage: 'ru',
    glossLanguage: 'en',
    partOfSpeech: 'noun',
    summary: summary,
  );

  EntryContent shown(String headword) => EntryContent.shown(
    entry: EntryView(
      pack: 'kaikki-ru-en',
      headword: headword,
      partOfSpeech: 'noun',
      pronunciations: const [],
      senses: const [],
      forms: const [],
      related: const [],
      source: const EntrySource(
        title: 'Russian-English',
        source: 'kaikki.org, English Wiktionary',
        sourceVersion: '2026-12-01',
        license: 'CC BY-SA 4.0',
        attribution: 'Wiktionary contributors',
      ),
    ),
  );

  Future<void> pump(WidgetTester tester, HistoryView view) {
    fake = FakeHistoryController(view);
    return tester.pumpWidget(
      MaterialApp(
        home: HistoryPage(
          createHistory: () => fake,
          createVisited: ({required visit}) {
            visited.add(visit);
            return FakeEntryController(shown('кот'));
          },
          createEntry: ({required pack, required entry}) =>
              throw 'no links here',
        ),
      ),
    );
  }

  testWidgets('opened entries are listed, the latest first', (tester) async {
    await pump(
      tester,
      HistoryView.listed(
        items: [item(2, 'кот', 'cat'), item(1, 'соба́ка', 'dog')],
      ),
    );
    final cat = tester.getTopLeft(find.text('кот'));
    final dog = tester.getTopLeft(find.text('соба́ка'));
    expect(cat.dy, lessThan(dog.dy));
    expect(find.text('dog'), findsOneWidget);
    expect(find.text('noun'), findsNWidgets(2));
    expect(find.text('ru → en'), findsNWidgets(2));
  });

  testWidgets('an entry opens from the list, which follows it to the top', (
    tester,
  ) async {
    await pump(
      tester,
      HistoryView.listed(
        items: [item(2, 'соба́ка', 'dog'), item(1, 'кот', 'cat')],
      ),
    );
    fake.next = HistoryView.listed(
      items: [item(3, 'кот', 'cat'), item(2, 'соба́ка', 'dog')],
    );
    await tester.tap(find.text('кот'));
    await tester.pumpAndSettle();
    expect(visited, [1]);
    expect(find.byType(HistoryPage), findsNothing);

    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(fake.events, ['refresh']);
    final cat = tester.getTopLeft(find.text('кот'));
    final dog = tester.getTopLeft(find.text('соба́ка'));
    expect(cat.dy, lessThan(dog.dy));
  });

  testWidgets('clearing asks first, then empties the list', (tester) async {
    await pump(tester, HistoryView.listed(items: [item(1, 'соба́ка', 'dog')]));
    await tester.tap(find.byTooltip('Clear history'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Cancel'));
    await tester.pumpAndSettle();
    expect(fake.events, isEmpty);
    expect(find.text('соба́ка'), findsOneWidget);

    await tester.tap(find.byTooltip('Clear history'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Clear'));
    await tester.pumpAndSettle();
    expect(fake.events, ['clear']);
    expect(find.text('Entries you open are listed here.'), findsOneWidget);
    expect(find.byTooltip('Clear history'), findsNothing);
  });

  testWidgets('a history that cannot be read says why', (tester) async {
    await pump(tester, const HistoryView.failed(message: 'damaged'));
    expect(find.text('The history could not be read: damaged'), findsOneWidget);
  });

  testWidgets('a history that could not be opened says so', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: HistoryPage(
          createHistory: () => throw 'no disk',
          createVisited: ({required visit}) => throw 'no disk',
          createEntry: ({required pack, required entry}) => throw 'no disk',
        ),
      ),
    );
    expect(
      find.text('The history could not be opened: no disk'),
      findsOneWidget,
    );
  });

  testWidgets('the page disposes its controller when it goes', (tester) async {
    await pump(tester, const HistoryView.listed(items: []));
    await tester.pumpWidget(const SizedBox());
    expect(fake.events, ['dispose']);
  });
}
