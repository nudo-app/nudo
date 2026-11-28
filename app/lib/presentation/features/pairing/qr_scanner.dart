import 'package:material_ui/material_ui.dart';
import 'package:mobile_scanner/mobile_scanner.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'qr_scanner.g.dart';

/// The camera view that reads QR codes. [onRead] gets the text of each code read (many
/// times for one code in front of the camera) and [onUnavailable] is called when the camera
/// cannot be used (no permission, no camera).
typedef QrScannerBuilder = Widget Function(
  BuildContext context, {
  required ValueChanged<String> onRead,
  required VoidCallback onUnavailable,
});

/// The real one, over mobile_scanner. A provider, so that widget tests put a fake view where
/// the camera would be.
@Riverpod(keepAlive: true)
QrScannerBuilder qrScanner(Ref ref) => _cameraView;

Widget _cameraView(
  BuildContext context, {
  required ValueChanged<String> onRead,
  required VoidCallback onUnavailable,
}) => _CameraView(onRead: onRead, onUnavailable: onUnavailable);

class _CameraView extends StatefulWidget {
  const _CameraView({required this.onRead, required this.onUnavailable});

  final ValueChanged<String> onRead;
  final VoidCallback onUnavailable;

  @override
  State<_CameraView> createState() => _CameraViewState();
}

class _CameraViewState extends State<_CameraView> {
  // QR only: nothing else is worth reading here.
  final _controller = MobileScannerController(formats: [BarcodeFormat.qrCode]);

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return MobileScanner(
      controller: _controller,
      onDetect: (capture) {
        for (final barcode in capture.barcodes) {
          final raw = barcode.rawValue;
          if (raw != null) widget.onRead(raw);
        }
      },
      errorBuilder: (context, error) {
        // Called in the middle of a build: tell the page after it.
        WidgetsBinding.instance.addPostFrameCallback((_) {
          if (mounted) widget.onUnavailable();
        });
        return const SizedBox.shrink();
      },
    );
  }
}
