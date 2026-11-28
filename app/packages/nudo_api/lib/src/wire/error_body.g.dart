// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'error_body.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_ErrorBody _$ErrorBodyFromJson(Map<String, dynamic> json) => _ErrorBody(
  error: json['error'] as String,
  code: json['code'] as String,
  args:
      (json['args'] as Map<String, dynamic>?)?.map((k, e) => MapEntry(k, e as String)) ??
      const <String, String>{},
  entity: json['entity'] as String?,
  reason: json['reason'] as String?,
  reference: json['reference'] as String?,
);

Map<String, dynamic> _$ErrorBodyToJson(_ErrorBody instance) => <String, dynamic>{
  'error': instance.error,
  'code': instance.code,
  'args': instance.args,
  'entity': ?instance.entity,
  'reason': ?instance.reason,
  'reference': ?instance.reference,
};
