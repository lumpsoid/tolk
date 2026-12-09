import 'package:flutter/material.dart';

import 'src/rust/api/app.dart';
import 'src/rust/frb_generated.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await RustLib.init();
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
      home: Scaffold(
        appBar: AppBar(title: const Text('Tolk')),
        body: Center(child: Text('Tolk $version')),
      ),
    );
  }
}
