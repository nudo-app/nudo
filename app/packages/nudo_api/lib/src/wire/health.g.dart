// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'health.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_Health _$HealthFromJson(Map<String, dynamic> json) => _Health(
  status: json['status'] as String,
  version: json['version'] as String,
  apiVersion: (json['api_version'] as num?)?.toInt() ?? 0,
);

Map<String, dynamic> _$HealthToJson(_Health instance) => <String, dynamic>{
  'status': instance.status,
  'version': instance.version,
  'api_version': instance.apiVersion,
};
