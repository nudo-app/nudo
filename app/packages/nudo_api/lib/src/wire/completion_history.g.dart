// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'completion_history.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_CompletionHistory _$CompletionHistoryFromJson(Map<String, dynamic> json) => _CompletionHistory(
  slots:
      (json['slots'] as List<dynamic>?)
          ?.map((e) => CompletionSlot.fromJson(e as Map<String, dynamic>))
          .toList() ??
      const <CompletionSlot>[],
);

Map<String, dynamic> _$CompletionHistoryToJson(_CompletionHistory instance) => <String, dynamic>{
  'slots': instance.slots,
};
