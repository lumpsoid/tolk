import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tolk/packs/packs_holder.dart';
import 'package:tolk/packs/packs_page.dart';
import 'package:tolk/src/rust/api/packs.dart';

import 'fake_packs_controller.dart';

void main() {
  late FakePacksController fake;

  setUp(() => fake = FakePacksController());

  Future<void> pump(WidgetTester tester) => tester.pumpWidget(
    MaterialApp(home: PacksPage(createPacks: () => PacksHolder(fake))),
  );

  /// Sets the view the screen pulls, then tells the holder it changed.
  Future<void> setView(WidgetTester tester, PacksView view) async {
    fake.current = view;
    fake.ping();
    await tester.pump();
  }

  PackItem pack(PackState state, {String? error}) => PackItem(
    id: 'kaikki-ru-en',
    title: 'Russian–English',
    sourceVersion: '2026-10-30',
    downloadSize: '51 MB',
    unpackedSize: '137 MB',
    state: state,
    error: error,
  );

  testWidgets('an available pack downloads when tapped', (tester) async {
    await pump(tester);
    await setView(
      tester,
      PacksView(
        catalog: const CatalogStatus.loaded(),
        packs: [pack(const PackState.available())],
      ),
    );
    expect(find.text('Russian–English'), findsOneWidget);
    expect(
      find.text('2026-10-30 · 51 MB download · 137 MB on device'),
      findsOneWidget,
    );
    await tester.tap(find.byTooltip('Download'));
    expect(fake.intents, ['install kaikki-ru-en']);
  });

  testWidgets('a download shows its progress and can be cancelled', (
    tester,
  ) async {
    await pump(tester);
    await setView(
      tester,
      PacksView(
        catalog: const CatalogStatus.loaded(),
        packs: [pack(const PackState.downloading(percent: 42))],
      ),
    );
    expect(find.text('Downloading 42%'), findsOneWidget);
    final bar = tester.widget<LinearProgressIndicator>(
      find.byType(LinearProgressIndicator),
    );
    expect(bar.value, 0.42);
    await tester.tap(find.byTooltip('Cancel'));
    expect(fake.intents, ['cancel kaikki-ru-en']);
  });

  testWidgets('a tile keeps its height through a download', (tester) async {
    await pump(tester);
    final heights = <double>[];
    for (final (state, error) in [
      (const PackState.available(), null),
      (const PackState.downloading(percent: 42), null),
      (const PackState.installed(), null),
      (const PackState.updateAvailable(), null),
      (const PackState.available(), 'the download does not match the catalog'),
    ]) {
      await setView(
        tester,
        PacksView(
          catalog: const CatalogStatus.loaded(),
          packs: [pack(state, error: error)],
        ),
      );
      heights.add(tester.getSize(find.byType(ListTile)).height);
    }
    expect(heights.toSet(), hasLength(1));
  });

  testWidgets('removing asks first', (tester) async {
    await pump(tester);
    await setView(
      tester,
      PacksView(
        catalog: const CatalogStatus.loaded(),
        packs: [pack(const PackState.installed())],
      ),
    );
    await tester.tap(find.byTooltip('Remove'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Keep'));
    await tester.pumpAndSettle();
    expect(fake.intents, isEmpty);
    await tester.tap(find.byTooltip('Remove'));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(TextButton, 'Remove'));
    await tester.pumpAndSettle();
    expect(fake.intents, ['remove kaikki-ru-en']);
  });

  testWidgets('a failed install says why', (tester) async {
    await pump(tester);
    await setView(
      tester,
      PacksView(
        catalog: const CatalogStatus.loaded(),
        packs: [
          pack(
            const PackState.available(),
            error: 'the download does not match the catalog',
          ),
        ],
      ),
    );
    expect(
      find.text('the download does not match the catalog'),
      findsOneWidget,
    );
  });

  testWidgets('a catalog that failed offers a retry', (tester) async {
    await pump(tester);
    await setView(
      tester,
      const PacksView(
        catalog: CatalogStatus.failed(message: 'offline'),
        packs: [],
      ),
    );
    expect(
      find.text('Could not get the list of dictionaries: offline'),
      findsOneWidget,
    );
    await tester.tap(find.text('Retry'));
    expect(fake.intents, ['refresh']);
  });

  testWidgets('a library that could not be opened says so', (tester) async {
    await tester.pumpWidget(
      MaterialApp(home: PacksPage(createPacks: () => throw 'no disk')),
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
