import 'package:flutter/material.dart';
import 'package:path_provider/path_provider.dart';

import 'packs/packs_page.dart';
import 'src/rust/api/app.dart';
import 'src/rust/api/packs.dart';
import 'src/rust/frb_generated.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await RustLib.init();
  // Without its library the app still starts: the packs screen says why it has none.
  try {
    openLibrary(dir: (await getApplicationSupportDirectory()).path);
  } catch (error) {
    debugPrint('pack library not opened: $error');
  }
  runApp(TolkApp(version: appVersion()));
}

class TolkApp extends StatelessWidget {
  const TolkApp({super.key, required this.version});

  /// The core's version, shown until there are screens to show.
  final String version;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Tolk',
      theme: ThemeData(colorSchemeSeed: Colors.indigo),
      darkTheme: ThemeData(
        colorSchemeSeed: Colors.indigo,
        brightness: Brightness.dark,
      ),
      home: Builder(
        builder: (context) => Scaffold(
          appBar: AppBar(
            title: const Text('Tolk'),
            actions: [
              IconButton(
                tooltip: 'Dictionaries',
                icon: const Icon(Icons.library_books_outlined),
                onPressed: () => Navigator.of(context).push(
                  MaterialPageRoute<void>(builder: (_) => const PacksPage()),
                ),
              ),
            ],
          ),
          body: Center(child: Text('Tolk $version')),
        ),
      ),
    );
  }
}
