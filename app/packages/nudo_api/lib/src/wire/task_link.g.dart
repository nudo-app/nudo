// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'task_link.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_TaskLink _$TaskLinkFromJson(Map<String, dynamic> json) => _TaskLink(
  id: const LinkIdConverter().fromJson(json['id'] as String),
  shortId: json['short_id'] as String,
  source: json['source'] as String,
  kind: $enumDecode(_$LinkKindEnumMap, json['kind'], unknownValue: LinkKind.unknown),
  remoteId: json['remote_id'] as String,
  url: json['url'] as String,
  title: json['title'] as String,
  state: $enumDecode(_$LinkStateEnumMap, json['state'], unknownValue: LinkState.unknown),
  name: json['name'] as String,
);

Map<String, dynamic> _$TaskLinkToJson(_TaskLink instance) => <String, dynamic>{
  'id': const LinkIdConverter().toJson(instance.id),
  'short_id': instance.shortId,
  'source': instance.source,
  'kind': _$LinkKindEnumMap[instance.kind]!,
  'remote_id': instance.remoteId,
  'url': instance.url,
  'title': instance.title,
  'state': _$LinkStateEnumMap[instance.state]!,
  'name': instance.name,
};

const _$LinkKindEnumMap = {
  LinkKind.issue: 'issue',
  LinkKind.pullRequest: 'pull_request',
  LinkKind.link: 'link',
  LinkKind.unknown: 'unknown',
};

const _$LinkStateEnumMap = {
  LinkState.open: 'open',
  LinkState.closed: 'closed',
  LinkState.merged: 'merged',
  LinkState.deleted: 'deleted',
  LinkState.unknown: '',
};
