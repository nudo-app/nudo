// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'stage_def.dart';
import 'stage_tone.dart';

/// `PALETTE` of `nudo_core::color`: the colors the server gives new labels.
const labelPalette = <String>[
  'b60205',
  'd93f0b',
  'fbca04',
  '0e8a16',
  '006b75',
  '1d76db',
  '5319e7',
  'e99695',
  'fef2c0',
  'c2e0c6',
  'c5def5',
  'd4c5f9',
];

/// `EXTRA_LABEL_COLORS` of `nudo_core::color`: more colors to choose for a label.
const extraLabelColors = <String>[
  '0052cc',
  'f9d0c4',
  'bfdadc',
  'bfd4f2',
  'ededed',
  'b0b0b0',
  '6e6e6e',
  '2d2d2d',
  '795548',
  'd7ccc8',
  'ff6f00',
  '8bc34a',
];

/// The colours of a stage on a dark and on a light background.
typedef StageColors = ({String dark, String light});

/// `TONE_COLORS` of `nudo_core::color` by tone, in the order of `StageTone::PICKABLE`.
const toneColors = <StageTone, StageColors>{
  StageTone.red: (dark: 'ff8787', light: 'd70000'),
  StageTone.green: (dark: '00d75f', light: '00af00'),
  StageTone.yellow: (dark: 'ffff00', light: 'af8700'),
  StageTone.blue: (dark: '5fafff', light: '005fd7'),
  StageTone.magenta: (dark: 'ff87d7', light: 'af0087'),
  StageTone.cyan: (dark: '5fffff', light: '008787'),
  StageTone.orange: (dark: 'ffaf5f', light: 'af5f00'),
  StageTone.lime: (dark: '87d75f', light: '5f8700'),
  StageTone.teal: (dark: '5fd7af', light: '00875f'),
  StageTone.azure: (dark: '5fd7ff', light: '005faf'),
  StageTone.violet: (dark: 'd787ff', light: '5f5faf'),
  StageTone.pink: (dark: 'ff87af', light: 'af005f'),
  StageTone.brightRed: (dark: 'ffafaf', light: 'af0000'),
  StageTone.brightGreen: (dark: '87ff87', light: '008700'),
  StageTone.brightYellow: (dark: 'ffff87', light: '875f00'),
  StageTone.brightBlue: (dark: '87afff', light: '0000d7'),
  StageTone.brightMagenta: (dark: 'ff5fff', light: '870087'),
  StageTone.brightCyan: (dark: '87ffff', light: '00afaf'),
};

/// `role_fallback` of `nudo_core::color`: the tone that stands for each role.
const roleFallbacks = <StageTone, StageTone>{
  StageTone.accent: StageTone.cyan,
  StageTone.success: StageTone.green,
  StageTone.warning: StageTone.yellow,
  StageTone.danger: StageTone.red,
};

/// `EXTRA_STAGE_COLORS` of `nudo_core::color`: pairs that follow no tone.
const extraStageColors = <StageColors>[
  (dark: 'ffd7d7', light: '870000'),
  (dark: 'ffd7af', light: 'af5f5f'),
  (dark: 'ffffd7', light: '5f5f00'),
  (dark: 'd7ffd7', light: '005f00'),
  (dark: 'd7ffff', light: '005f5f'),
  (dark: 'd7d7ff', light: '5f00af'),
  (dark: 'ff875f', light: 'd7005f'),
  (dark: 'ffd75f', light: '875f5f'),
  (dark: 'afff5f', light: '5f875f'),
  (dark: '5fffaf', light: '00af5f'),
  (dark: 'afafff', light: '5f00d7'),
  (dark: 'ff5fd7', light: 'd700af'),
  (dark: 'eeeeee', light: '262626'),
  (dark: 'c6c6c6', light: '444444'),
  (dark: 'a8a8a8', light: '585858'),
  (dark: 'd7d7af', light: '5f5f5f'),
  (dark: 'd7af87', light: 'af875f'),
  (dark: 'd7af5f', light: '5f0000'),
];

/// `StageDef::MANDATORY`: the stages no project can lack.
const mandatoryStages = <StageDef>[
  StageDef(id: 'open', color: '5fafff', colorLight: '005fd7', tone: StageTone.blue),
  StageDef(id: 'needs-input', color: 'ff8787', colorLight: 'd70000', tone: StageTone.danger),
];

/// `StageDef::TEMPLATE`: the stages offered after the mandatory ones.
const templateStages = <StageDef>[
  StageDef(
    id: 'planning',
    color: '5fffff',
    colorLight: '008787',
    blink: true,
    tone: StageTone.accent,
  ),
  StageDef(id: 'ready', color: '00d75f', colorLight: '00af00', tone: StageTone.success),
  StageDef(
    id: 'in-progress',
    color: 'ffff00',
    colorLight: 'af8700',
    blink: true,
    tone: StageTone.warning,
  ),
  StageDef(
    id: 'on-review',
    color: 'ff87d7',
    colorLight: 'af0087',
    blink: true,
    tone: StageTone.magenta,
  ),
];
