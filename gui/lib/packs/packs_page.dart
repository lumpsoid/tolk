import 'package:flutter/material.dart';

import '../src/rust/api/packs.dart';
import 'packs_holder.dart';

/// The dictionaries to download, and the ones on the device.
class PacksPage extends StatefulWidget {
  const PacksPage({this.createPacks = PacksHolder.new, super.key});

  /// Makes the screen's state. The page disposes it when it goes. It throws when the pack
  /// library could not be opened at startup.
  final PacksHolder Function() createPacks;

  @override
  State<PacksPage> createState() => _PacksPageState();
}

class _PacksPageState extends State<PacksPage> {
  /// Null when the library could not be opened, and [_failure] says why.
  PacksHolder? _packs;
  String? _failure;

  @override
  void initState() {
    super.initState();
    try {
      _packs = widget.createPacks();
    } catch (error) {
      _failure = '$error';
    }
  }

  @override
  void dispose() {
    _packs?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final packs = _packs;
    return Scaffold(
      appBar: AppBar(
        title: const Text('Dictionaries'),
        actions: [
          if (packs != null)
            IconButton(
              tooltip: 'Refresh',
              icon: const Icon(Icons.refresh),
              onPressed: packs.refresh,
            ),
        ],
      ),
      body: packs == null
          ? _Note('The dictionaries could not be opened: $_failure')
          : ListenableBuilder(
              listenable: packs,
              builder: (context, _) => _Body(packs: packs),
            ),
    );
  }
}

class _Body extends StatelessWidget {
  const _Body({required this.packs});

  final PacksHolder packs;

  @override
  Widget build(BuildContext context) {
    final view = packs.view;
    final status = switch (view.catalog) {
      CatalogStatus_Loading() => const LinearProgressIndicator(),
      CatalogStatus_Failed(:final message) => _Banner(
        text: 'Could not get the list of dictionaries: $message',
        onRetry: packs.refresh,
      ),
      CatalogStatus_Unsupported() => const _Banner(
        text:
            'The dictionaries on offer are made for another version of Tolk. '
            'Update the app to get them.',
      ),
      CatalogStatus_Idle() || CatalogStatus_Loaded() => null,
    };
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        ?status,
        Expanded(
          child: view.packs.isEmpty
              ? switch (view.catalog) {
                  CatalogStatus_Loading() => const SizedBox.shrink(),
                  _ => const _Note('No dictionaries.'),
                }
              : ListView(
                  children: [
                    for (final pack in view.packs)
                      _PackTile(pack: pack, packs: packs),
                  ],
                ),
        ),
      ],
    );
  }
}

class _PackTile extends StatelessWidget {
  const _PackTile({required this.pack, required this.packs});

  final PackItem pack;
  final PacksHolder packs;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final details = [
      ?pack.sourceVersion,
      if (pack.downloadSize case final size?) '$size download',
      if (pack.unpackedSize case final size?) '$size on device',
    ].join(' · ');
    return ListTile(
      title: Text(pack.title),
      // Two lines whatever the state, so a tile keeps its height through a download and the
      // tiles below it stay where they are.
      subtitle: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(details, maxLines: 1, overflow: TextOverflow.ellipsis),
          _status(theme),
        ],
      ),
      trailing: Row(
        mainAxisSize: MainAxisSize.min,
        children: _actions(context),
      ),
    );
  }

  /// One line: the last failure if there is one, else the pack's state; a download's bar fills
  /// the rest of the line.
  Widget _status(ThemeData theme) {
    Text line(String text, [Color? color]) => Text(
      text,
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
      style: color == null ? null : TextStyle(color: color),
    );
    if (pack.error case final error?) {
      return line(error, theme.colorScheme.error);
    }
    return switch (pack.state) {
      PackState_Available() => line('Not installed'),
      PackState_Installed() => line('Installed'),
      PackState_UpdateAvailable() => line('Installed, update available'),
      PackState_Unreadable(:final reason) => line('Cannot be opened: $reason'),
      PackState_Downloading(:final percent) => Row(
        children: [
          line('Downloading $percent%'),
          const SizedBox(width: 12),
          Expanded(child: LinearProgressIndicator(value: percent / 100)),
        ],
      ),
    };
  }

  List<Widget> _actions(BuildContext context) {
    final install = IconButton(
      tooltip: 'Download',
      icon: const Icon(Icons.download),
      onPressed: () => packs.install(pack.id),
    );
    final remove = IconButton(
      tooltip: 'Remove',
      icon: const Icon(Icons.delete_outline),
      onPressed: () => _confirmRemove(context),
    );
    return switch (pack.state) {
      PackState_Available() => [install],
      PackState_Downloading() => [
        IconButton(
          tooltip: 'Cancel',
          icon: const Icon(Icons.close),
          onPressed: () => packs.cancel(pack.id),
        ),
      ],
      PackState_Installed() => [remove],
      PackState_UpdateAvailable() => [
        IconButton(
          tooltip: 'Update',
          icon: const Icon(Icons.update),
          onPressed: () => packs.install(pack.id),
        ),
        remove,
      ],
      // Offered again only when the catalog has it: a download size says so.
      PackState_Unreadable() => [
        if (pack.downloadSize != null) install,
        remove,
      ],
    };
  }

  Future<void> _confirmRemove(BuildContext context) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text('Remove ${pack.title}?'),
        content: const Text('It can be downloaded again later.'),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: const Text('Keep'),
          ),
          TextButton(
            onPressed: () => Navigator.of(context).pop(true),
            child: const Text('Remove'),
          ),
        ],
      ),
    );
    if (confirmed ?? false) packs.remove(pack.id);
  }
}

class _Banner extends StatelessWidget {
  const _Banner({required this.text, this.onRetry});

  final String text;
  final VoidCallback? onRetry;

  @override
  Widget build(BuildContext context) {
    return Material(
      color: Theme.of(context).colorScheme.surfaceContainerHighest,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(16, 8, 8, 8),
        child: Row(
          children: [
            Expanded(child: Text(text)),
            if (onRetry case final onRetry?)
              TextButton(onPressed: onRetry, child: const Text('Retry')),
          ],
        ),
      ),
    );
  }
}

class _Note extends StatelessWidget {
  const _Note(this.text);

  final String text;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Text(text, textAlign: TextAlign.center),
      ),
    );
  }
}
