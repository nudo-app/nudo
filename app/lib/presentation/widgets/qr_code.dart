import 'package:flutter/widgets.dart';
import 'package:qr/qr.dart';

/// The QR code of [data], drawn as squares in [color] over [background], with the quiet zone
/// the format asks for. It is [size] wide and tall.
class QrCodeView extends StatelessWidget {
  const QrCodeView({
    super.key,
    required this.data,
    this.size = 240,
    this.color = const Color(0xFF000000),
    this.background = const Color(0xFFFFFFFF),
  });

  final String data;
  final double size;
  final Color color;
  final Color background;

  @override
  Widget build(BuildContext context) {
    return CustomPaint(
      size: Size.square(size),
      painter: QrPainter(data: data, color: color, background: background),
    );
  }
}

/// Paints the QR code of [data].
class QrPainter extends CustomPainter {
  QrPainter({required this.data, required this.color, required this.background})
    : _image = QrImage(
        QrCode(payload: QrPayload.fromString(data), errorCorrectLevel: QrErrorCorrectLevel.medium),
      );

  /// The modules of white around the code that a reader needs.
  static const quietZone = 4;

  final String data;
  final Color color;
  final Color background;
  final QrImage _image;

  /// How many modules the code has on a side, without the quiet zone.
  int get moduleCount => _image.moduleCount;

  /// Whether the module at [row], [col] is dark.
  bool isDark(int row, int col) => _image.isDark(row, col);

  @override
  void paint(Canvas canvas, Size size) {
    canvas.drawRect(Offset.zero & size, Paint()..color = background);
    final modules = _image.moduleCount;
    final cell = size.shortestSide / (modules + 2 * quietZone);
    final paint = Paint()
      ..color = color
      ..isAntiAlias = false;
    for (var row = 0; row < modules; row++) {
      for (var col = 0; col < modules; col++) {
        if (!_image.isDark(row, col)) continue;
        // A hair of overlap, so that no seam shows between neighbours at fractional sizes.
        canvas.drawRect(
          Rect.fromLTWH((col + quietZone) * cell, (row + quietZone) * cell, cell + 0.5, cell + 0.5),
          paint,
        );
      }
    }
  }

  @override
  bool shouldRepaint(QrPainter old) =>
      old.data != data || old.color != color || old.background != background;
}
