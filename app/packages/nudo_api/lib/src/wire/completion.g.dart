// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'completion.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_Completion _$CompletionFromJson(Map<String, dynamic> json) => _Completion(
  completedAt: const NullableUtcConverter().fromJson(json['completed_at'] as String?),
);

Map<String, dynamic> _$CompletionToJson(_Completion instance) => <String, dynamic>{
  'completed_at': ?const NullableUtcConverter().toJson(instance.completedAt),
};
