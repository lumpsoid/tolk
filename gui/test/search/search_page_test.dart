import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tolk/packs/packs_holder.dart';
import 'package:tolk/entry/entry_page.dart';
import 'package:tolk/history/history_page.dart';
import 'package:tolk/packs/packs_page.dart';
import 'package:tolk/search/search_holder.dart';
import 'package:tolk/search/search_page.dart';
import 'package:tolk/src/rust/api/entry.dart';
import 'package:tolk/src/rust/api/history.dart';
import 'package:tolk/src/rust/api/search.dart';

import '../entry/fake_entry_controller.dart';
import '../history/fake_history_controller.dart';
import '../packs/fake_packs_controller.dart';
import 'fake_search_controller.dart';

void main() {
  late FakeSearchController fake;

  /// What each entry screen opened from the results asked for.
  late List<(String, int)> opened;

  /// Text sent from another app.
  late StreamController<String> lookups;

  setUp(() {
    fake = FakeSearchController();
    opened = [];
    lookups = StreamController<String>();
  });

  Future<void> pump(WidgetTester tester) => tester.pumpWidget(
    MaterialApp(
      home: SearchPage(
        version: '9.9.9',
        createSearch: () => SearchHolder(fake),
        createPacks: () => PacksHolder(FakePacksController()),
        createEntry: ({required pack, required entry}) {
          opened.add((pack, entry));
          return FakeEntryController(const EntryContent.missing());
        },
        createHistory: () =>
            FakeHistoryController(const HistoryView.listed(items: [])),
        lookups: lookups.stream,
      ),
    ),
  );

  /// Sets the view the screen pulls, then tells the holder it changed.
  Future<void> setResults(WidgetTester tester, SearchResults results) async {
    fake.current = SearchView(query: fake.current.query, results: results);
    fake.ping();
    await tester.pump();
  }

  SearchHit hit(String headword, String summary, HitKind kind) => SearchHit(
    pack: 'kaikki-ru-en',
    entry: 1,
    headword: headword,
    headwordLanguage: 'ru',
    glossLanguage: 'en',
    partOfSpeech: 'noun',
    summary: summary,
    kind: kind,
  );

  testWidgets('typing shows what matches', (tester) async {
    await pump(tester);
    await setResults(tester, const SearchResults.idle());
    expect(
      find.text('Type a word to look it up.\n\nTolk 9.9.9'),
      findsOneWidget,
    );
    fake.answer = (query) => SearchResults.found(
      hits: [
        hit('соба́ка', 'dog', HitKind.exact),
        hit('соба́чка', 'doggy', HitKind.prefix),
        hit('сабака', 'misspelling of собака', HitKind.fuzzy),
      ],
    );
    await tester.enterText(find.byType(TextField), 'собака');
    await tester.pump();
    expect(fake.queries, ['собака']);
    expect(find.text('соба́ка'), findsOneWidget);
    expect(find.text('dog'), findsOneWidget);
    expect(find.text('noun'), findsNWidgets(2));
    expect(find.text('noun · spelled alike'), findsOneWidget);
    expect(find.text('ru → en'), findsNWidgets(3));
  });

  testWidgets('tapping a result opens its entry', (tester) async {
    await pump(tester);
    fake.answer = (query) =>
        SearchResults.found(hits: [hit('соба́ка', 'dog', HitKind.exact)]);
    await tester.enterText(find.byType(TextField), 'собака');
    await tester.pump();
    await tester.tap(find.text('соба́ка'));
    await tester.pumpAndSettle();
    expect(find.byType(EntryPage), findsOneWidget);
    expect(opened, [('kaikki-ru-en', 1)]);
  });

  testWidgets('text sent from another app comes back to the search', (
    tester,
  ) async {
    await pump(tester);
    fake.answer = (query) =>
        SearchResults.found(hits: [hit('соба́ка', 'dog', HitKind.exact)]);
    await tester.enterText(find.byType(TextField), 'собака');
    await tester.pump();
    await tester.tap(find.text('соба́ка'));
    await tester.pumpAndSettle();
    expect(find.byType(EntryPage), findsOneWidget);

    fake.answer = (query) =>
        SearchResults.found(hits: [hit('ко́шка', 'cat', HitKind.exact)]);
    lookups.add('кошка');
    await tester.pumpAndSettle();
    expect(find.byType(EntryPage), findsNothing);
    expect(fake.queries, ['собака', 'кошка']);
    expect(find.widgetWithText(TextField, 'кошка'), findsOneWidget);
    expect(find.text('ко́шка'), findsOneWidget);
  });

  testWidgets('the history button opens the history', (tester) async {
    await pump(tester);
    await tester.tap(find.byTooltip('History'));
    await tester.pumpAndSettle();
    expect(find.byType(HistoryPage), findsOneWidget);
  });

  testWidgets('a query that matches nothing says so', (tester) async {
    await pump(tester);
    fake.answer = (query) => const SearchResults.found(hits: []);
    await tester.enterText(find.byType(TextField), 'жираф');
    await tester.pump();
    expect(find.text('Nothing found for “жираф”.'), findsOneWidget);
  });

  testWidgets('with no dictionaries it points to the dictionaries screen', (
    tester,
  ) async {
    await pump(tester);
    await setResults(tester, const SearchResults.noPacks());
    expect(find.text('No dictionaries yet.'), findsOneWidget);
    await tester.tap(find.text('Get dictionaries'));
    // The dictionaries screen's catalog is loading, its bar never settles: pump the route in.
    await tester.pump();
    await tester.pump(const Duration(seconds: 1));
    expect(find.byType(PacksPage), findsOneWidget);
  });

  testWidgets('packs opened after the screen show at once', (tester) async {
    await pump(tester);
    expect(find.byType(LinearProgressIndicator), findsOneWidget);
    await setResults(tester, const SearchResults.idle());
    expect(find.byType(LinearProgressIndicator), findsNothing);
  });

  testWidgets('a library that could not be opened says so', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: SearchPage(version: '9.9.9', createSearch: () => throw 'no disk'),
      ),
    );
    expect(
      find.text('The dictionaries could not be opened: no disk'),
      findsOneWidget,
    );
  });

  testWidgets('leaving the screen stops the pings, then closes', (
    tester,
  ) async {
    await pump(tester);
    await tester.pumpWidget(const SizedBox());
    expect(fake.events.skipWhile((event) => event != 'cancel'), [
      'cancel',
      'close',
      'dispose',
    ]);
  });
}
