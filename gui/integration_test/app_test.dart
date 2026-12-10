// Live: the real bridge, built by the native-assets hook.
// Run on a desktop: flutter test integration_test -d linux
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:tolk/main.dart' as app;

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets(
    'the app starts on the real bridge, searches, opens a result, its dictionaries and its history',
    (tester) async {
      await app.main();
      // The packs open on a thread: pump frames rather than settle, and assert nothing about
      // which packs this machine has.
      await tester.pump(const Duration(milliseconds: 500));
      expect(find.textContaining('could not be opened'), findsNothing);
      await tester.enterText(find.byType(TextField), 'dog');
      await tester.pump(const Duration(milliseconds: 500));
      expect(find.textContaining('search failed'), findsNothing);

      // With packs installed, open the first result and come back.
      final hits = find.byType(ListTile);
      if (hits.evaluate().isNotEmpty) {
        await tester.tap(hits.first);
        await tester.pump(const Duration(milliseconds: 500));
        expect(find.textContaining('could not be'), findsNothing);
        expect(find.textContaining('no longer there'), findsNothing);
        await tester.pageBack();
        await tester.pump(const Duration(milliseconds: 500));
      }

      // The catalog's fetch may still be running: pump frames rather than settle, and assert
      // nothing about the network.
      await tester.tap(find.byTooltip('Dictionaries'));
      await tester.pump(const Duration(milliseconds: 500));
      expect(find.text('Dictionaries'), findsOneWidget);
      expect(find.textContaining('could not be opened'), findsNothing);

      // Back again, which closes the screen's controller.
      await tester.pageBack();
      await tester.pump(const Duration(milliseconds: 500));
      expect(find.byType(BackButton), findsNothing);

      // The history, with the result opened above when there was one.
      await tester.tap(find.byTooltip('History'));
      await tester.pumpAndSettle();
      expect(find.text('History'), findsOneWidget);
      expect(find.textContaining('could not be'), findsNothing);
      await tester.pageBack();
      await tester.pumpAndSettle();
    },
  );
}
