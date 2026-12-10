import 'dart:io';

import 'package:flutter/material.dart';
import 'package:path_provider/path_provider.dart';

import 'process_text.dart';
import 'search/search_holder.dart';
import 'search/search_page.dart';
import 'src/rust/api/app.dart';
import 'src/rust/api/history.dart';
import 'src/rust/api/packs.dart';
import 'src/rust/frb_generated.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await RustLib.init();
  // Without its library the app still starts: each screen says why it has no packs.
  final dir = (await getApplicationSupportDirectory()).path;
  try {
    openLibrary(dir: dir);
  } catch (error) {
    debugPrint('pack library not opened: $error');
  }
  // Without its history the app still shows entries; it does not remember them.
  try {
    openHistory(dir: dir);
  } catch (error) {
    debugPrint('history not opened: $error');
  }
  runApp(
    TolkApp(
      version: appVersion(),
      lookups: Platform.isAndroid ? processText() : const Stream.empty(),
    ),
  );
}

class TolkApp extends StatelessWidget {
  const TolkApp({
    super.key,
    required this.version,
    this.createSearch = SearchHolder.new,
    this.lookups = const Stream.empty(),
  });

  /// The core's version, shown while nothing is typed.
  final String version;

  /// Makes the search screen's state; tests hand in a fake.
  final SearchHolder Function() createSearch;

  /// Text sent from another app to look up, for [SearchPage].
  final Stream<String> lookups;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Tolk',
      theme: ThemeData(colorSchemeSeed: Colors.indigo),
      darkTheme: ThemeData(
        colorSchemeSeed: Colors.indigo,
        brightness: Brightness.dark,
      ),
      home: SearchPage(
        version: version,
        createSearch: createSearch,
        lookups: lookups,
      ),
    );
  }
}
