// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'completion_slot.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_CompletionSlot _$CompletionSlotFromJson(Map<String, dynamic> json) => _CompletionSlot(
  start: const UtcConverter().fromJson(json['start'] as String),
  count: (json['count'] as num?)?.toInt() ?? 0,
);

Map<String, dynamic> _$CompletionSlotToJson(_CompletionSlot instance) => <String, dynamic>{
  'start': const UtcConverter().toJson(instance.start),
  'count': instance.count,
};
