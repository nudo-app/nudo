// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'reorder_request.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_ReorderRequest _$ReorderRequestFromJson(Map<String, dynamic> json) => _ReorderRequest(
  after: const NullableTaskIdConverter().fromJson(json['after'] as String?),
  before: const NullableTaskIdConverter().fromJson(json['before'] as String?),
);

Map<String, dynamic> _$ReorderRequestToJson(_ReorderRequest instance) => <String, dynamic>{
  'after': ?const NullableTaskIdConverter().toJson(instance.after),
  'before': ?const NullableTaskIdConverter().toJson(instance.before),
};
