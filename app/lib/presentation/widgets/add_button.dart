import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';

/// The round add button centred at the foot of a page. It opens [adder] (the field that adds
/// a task or a subtask) in a sheet over the page and above the keyboard; back, a tap outside
/// or a swipe down puts it away.
class AddButton extends StatelessWidget {
  const AddButton({super.key, required this.adder});

  final Widget adder;

  @override
  Widget build(BuildContext context) => FloatingActionButton(
    key: const Key('add-task'),
    tooltip: context.t.tasks.add,
    shape: const CircleBorder(),
    onPressed: () => showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      builder: (context) => Padding(
        padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
        child: SafeArea(child: adder),
      ),
    ),
    child: const Icon(Icons.add),
  );
}
