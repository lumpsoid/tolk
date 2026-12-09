// Live: the real bridge, built by the native-assets hook.
// Run on a desktop: flutter test integration_test -d linux
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:tolk/main.dart' as app;

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('the app shows the version from rust', (tester) async {
    await app.main();
    await tester.pumpAndSettle();
    expect(find.text('Tolk 0.1.0'), findsOneWidget);
  });
}
