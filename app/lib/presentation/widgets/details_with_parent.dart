import 'dart:math' as math;

import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

/// The details of a row that names its parent: [details], [separator] and [parent] on one
/// line when the three fit in it whole; else [parent] under [details], without [separator].
/// A `Wrap` cannot drop the separator, and a `LayoutBuilder` has no intrinsic height, which
/// the row needs.
class DetailsWithParent extends MultiChildRenderObjectWidget {
  DetailsWithParent({
    super.key,
    required Widget details,
    required Widget separator,
    required Widget parent,
  }) : super(
         children: [
           details,
           ExcludeSemantics(child: separator),
           parent,
         ],
       );

  @override
  RenderObject createRenderObject(BuildContext context) => _RenderDetailsWithParent();
}

class _DetailsParentData extends ContainerBoxParentData<RenderBox> {}

class _RenderDetailsWithParent extends RenderBox
    with
        ContainerRenderObjectMixin<RenderBox, _DetailsParentData>,
        RenderBoxContainerDefaultsMixin<RenderBox, _DetailsParentData> {
  /// The space on each side of the separator.
  static const _gap = 4.0;

  /// Whether the last layout put everything on one line.
  bool _oneLine = true;

  RenderBox get _details => firstChild!;
  RenderBox get _separator => childAfter(firstChild!)!;
  RenderBox get _parent => lastChild!;

  @override
  void setupParentData(RenderBox child) {
    if (child.parentData is! _DetailsParentData) child.parentData = _DetailsParentData();
  }

  /// The width of the three on one line, each whole.
  double get _wholeWidth =>
      _details.getMaxIntrinsicWidth(double.infinity) +
      _separator.getMaxIntrinsicWidth(double.infinity) +
      _parent.getMaxIntrinsicWidth(double.infinity) +
      2 * _gap;

  /// Lays the children out with [layout] and returns the size, whether it is one line and
  /// where [_parent] goes.
  ({Size size, bool oneLine, Offset parent}) _arrange(
    BoxConstraints constraints,
    ChildLayouter layout,
  ) {
    final loose = BoxConstraints(maxWidth: constraints.maxWidth);
    final details = layout(_details, loose);
    final separator = layout(_separator, loose);
    final parent = layout(_parent, loose);
    final oneLine = _wholeWidth <= constraints.maxWidth;
    final at = oneLine
        ? Offset(details.width + separator.width + 2 * _gap, 0)
        : Offset(0, details.height);
    final size = Size(
      math.max(details.width, at.dx + parent.width),
      math.max(details.height, at.dy + parent.height),
    );
    return (size: constraints.constrain(size), oneLine: oneLine, parent: at);
  }

  @override
  void performLayout() {
    final arranged = _arrange(constraints, ChildLayoutHelper.layoutChild);
    size = arranged.size;
    _oneLine = arranged.oneLine;
    (_separator.parentData! as _DetailsParentData).offset = Offset(_details.size.width + _gap, 0);
    (_parent.parentData! as _DetailsParentData).offset = arranged.parent;
  }

  @override
  Size computeDryLayout(BoxConstraints constraints) =>
      _arrange(constraints, ChildLayoutHelper.dryLayoutChild).size;

  @override
  double computeMinIntrinsicWidth(double height) =>
      math.max(_details.getMinIntrinsicWidth(height), _parent.getMinIntrinsicWidth(height));

  @override
  double computeMaxIntrinsicWidth(double height) => _wholeWidth;

  @override
  double computeMinIntrinsicHeight(double width) =>
      getDryLayout(BoxConstraints(maxWidth: width)).height;

  @override
  double computeMaxIntrinsicHeight(double width) => computeMinIntrinsicHeight(width);

  @override
  bool paintsChild(RenderBox child) => _oneLine || child != _separator;

  @override
  void paint(PaintingContext context, Offset offset) {
    for (var child = firstChild; child != null; child = childAfter(child)) {
      if (!paintsChild(child)) continue;
      context.paintChild(child, offset + (child.parentData! as _DetailsParentData).offset);
    }
  }
}
