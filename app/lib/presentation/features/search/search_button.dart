import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo_api/nudo_api.dart';

/// The magnifying glass of an app bar: it opens the search, of [project] or of everything.
class SearchButton extends StatelessWidget {
  const SearchButton({super.key, this.project});

  final ProjectId? project;

  @override
  Widget build(BuildContext context) => IconButton(
    key: const Key('search'),
    icon: const Icon(Icons.search),
    tooltip: context.t.views.search.action,
    onPressed: () => unawaited(context.router.push(SearchRoute(projectId: project?.value))),
  );
}
