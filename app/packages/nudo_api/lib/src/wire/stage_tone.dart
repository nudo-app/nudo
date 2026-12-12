// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:json_annotation/json_annotation.dart';

/// How a stage is coloured when it follows the theme (ADR 0137): one of the 12 ANSI colours
/// of the terminal, one of 6 mixed between them (ADR 0146) or a role of the theme. The
/// `color` of the stage stays as the fallback for whoever does not know the tone.
enum StageTone {
  @JsonValue('red')
  red('red'),
  @JsonValue('green')
  green('green'),
  @JsonValue('yellow')
  yellow('yellow'),
  @JsonValue('blue')
  blue('blue'),
  @JsonValue('magenta')
  magenta('magenta'),
  @JsonValue('cyan')
  cyan('cyan'),
  @JsonValue('bright-red')
  brightRed('bright-red'),
  @JsonValue('bright-green')
  brightGreen('bright-green'),
  @JsonValue('bright-yellow')
  brightYellow('bright-yellow'),
  @JsonValue('bright-blue')
  brightBlue('bright-blue'),
  @JsonValue('bright-magenta')
  brightMagenta('bright-magenta'),
  @JsonValue('bright-cyan')
  brightCyan('bright-cyan'),
  @JsonValue('orange')
  orange('orange'),
  @JsonValue('lime')
  lime('lime'),
  @JsonValue('teal')
  teal('teal'),
  @JsonValue('azure')
  azure('azure'),
  @JsonValue('violet')
  violet('violet'),
  @JsonValue('pink')
  pink('pink'),
  @JsonValue('accent')
  accent('accent'),
  @JsonValue('success')
  success('success'),
  @JsonValue('warning')
  warning('warning'),
  @JsonValue('danger')
  danger('danger');

  const StageTone(this.value);

  /// The text on the wire.
  final String value;
}
