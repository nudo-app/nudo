// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pairing.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_Pairing _$PairingFromJson(Map<String, dynamic> json) => _Pairing(
  code: json['code'] as String,
  expiresAt: const UtcConverter().fromJson(json['expires_at'] as String),
);

Map<String, dynamic> _$PairingToJson(_Pairing instance) => <String, dynamic>{
  'code': instance.code,
  'expires_at': const UtcConverter().toJson(instance.expiresAt),
};
