// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'add_link.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_AddLink _$AddLinkFromJson(Map<String, dynamic> json) => _AddLink(
  newRemote: json['new_remote'] as bool? ?? false,
  service: json['service'] as String?,
  url: json['url'] as String? ?? '',
);

Map<String, dynamic> _$AddLinkToJson(_AddLink instance) => <String, dynamic>{
  'new_remote': instance.newRemote,
  'service': instance.service,
  'url': instance.url,
};
