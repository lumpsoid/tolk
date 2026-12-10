import 'package:flutter_test/flutter_test.dart';
import 'package:tolk/main.dart';
import 'package:tolk/search/search_holder.dart';
import 'package:tolk/src/rust/api/search.dart';

import 'search/fake_search_controller.dart';

void main() {
  testWidgets('the app opens on search and shows its version', (tester) async {
    final fake = FakeSearchController()
      ..current = const SearchView(query: '', results: SearchResults.idle());
    await tester.pumpWidget(
      TolkApp(version: '9.9.9', createSearch: () => SearchHolder(fake)),
    );
    expect(
      find.text('Type a word to look it up.\n\nTolk 9.9.9'),
      findsOneWidget,
    );
  });
}
