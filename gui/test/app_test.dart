import 'package:flutter_test/flutter_test.dart';
import 'package:tolk/main.dart';

void main() {
  testWidgets('the app shows the version it is given', (tester) async {
    await tester.pumpWidget(const TolkApp(version: '9.9.9'));
    expect(find.text('Tolk 9.9.9'), findsOneWidget);
  });
}
