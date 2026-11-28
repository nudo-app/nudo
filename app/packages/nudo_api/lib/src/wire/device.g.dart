// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'device.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_Device _$DeviceFromJson(Map<String, dynamic> json) => _Device(
  id: json['id'] as String,
  deviceName: json['device_name'] as String,
  createdAt: const UtcConverter().fromJson(json['created_at'] as String),
  current: json['current'] as bool? ?? false,
  lastUsedAt: const NullableUtcConverter().fromJson(json['last_used_at'] as String?),
);

Map<String, dynamic> _$DeviceToJson(_Device instance) => <String, dynamic>{
  'id': instance.id,
  'device_name': instance.deviceName,
  'created_at': const UtcConverter().toJson(instance.createdAt),
  'current': instance.current,
  'last_used_at': const NullableUtcConverter().toJson(instance.lastUsedAt),
};
