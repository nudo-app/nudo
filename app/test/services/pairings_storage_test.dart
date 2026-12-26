import 'dart:convert';

import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/services/storage.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../support/fakes.dart';

/// A Keychain in memory, whose calls fail when told to.
class MemorySecure extends Fake implements FlutterSecureStorage {
  final values = <String, String>{};
  var failReads = false;
  var failWrites = false;
  var failDeletes = false;
  var writes = 0;

  /// How many reads fail before one works.
  var readErrors = 0;

  @override
  dynamic noSuchMethod(Invocation invocation) {
    final key = invocation.namedArguments[#key] as String;
    switch (invocation.memberName) {
      case #read:
        return Future<String?>(() {
          if (failReads || readErrors-- > 0) throw Exception('locked');
          return values[key];
        });
      case #write:
        return Future<void>(() {
          if (failWrites) throw Exception('locked');
          writes++;
          values[key] = invocation.namedArguments[#value] as String;
        });
      case #delete:
        return Future<void>(() {
          if (failDeletes) throw Exception('locked');
          values.remove(key);
        });
    }
    return super.noSuchMethod(invocation);
  }
}

const _other = Pairing(server: 'https://other.example', token: 'their-token', device: 'tablet');
const _old = '{"server":"https://nudo.example","token":"secret","device":"phone"}';

void main() {
  late MemorySecure secure;

  StorageService storage() => StorageService(
    secure: secure,
    retryDelay: Duration.zero,
    preferences: SharedPreferences.getInstance,
  );

  Future<SharedPreferences> preferences() => SharedPreferences.getInstance();

  void expectPairings(SavedPairings saved, List<Pairing> all, Pairing? active) {
    expect(saved.all, all);
    expect(saved.active, active);
  }

  setUp(() {
    secure = MemorySecure();
    SharedPreferences.setMockInitialValues({installedKey: true});
  });

  group('the single pairing of an older app', () {
    setUp(() {
      secure.values[pairingKey] = _old;
      SharedPreferences.setMockInitialValues({installedKey: true, lastViewKey: 'all'});
    });

    Future<void> expectMoved() async {
      expectPairings(await storage().readPairings(), [aPairing], aPairing);
      expect(secure.values.keys, [pairingsKey]);
      expect((await preferences()).containsKey(lastViewKey), isFalse);
      expect(await storage().lastView(aPairing.server), const AllView());
    }

    test('becomes the active one of the list, with its last view', () async {
      await expectMoved();
    });

    test('is moved once', () async {
      await expectMoved();
      await expectMoved();
      expect(secure.writes, 1);
    });

    test('stays if the list cannot be written, and is moved later', () async {
      secure.failWrites = true;

      expectPairings(await storage().readPairings(), [aPairing], aPairing);
      expect(secure.values, {pairingKey: _old});

      secure.failWrites = false;
      await expectMoved();
    });

    test('left behind by an app closed in the middle is deleted', () async {
      secure.failDeletes = true;

      expectPairings(await storage().readPairings(), [aPairing], aPairing);
      expect(secure.values.keys, containsAll([pairingKey, pairingsKey]));

      secure.failDeletes = false;
      await expectMoved();
    });

    test('does not come back once removed', () async {
      secure.failDeletes = true;
      await storage().readPairings();
      await storage().removePairing(aPairing);
      secure.failDeletes = false;

      expectPairings(await storage().readPairings(), [], null);
      expectPairings(await storage().readPairings(), [], null);
      expect(secure.values.keys, [pairingsKey]);
    });

    test('does not replace a newer pairing of its server', () async {
      const again = Pairing(server: 'https://nudo.example', token: 'new-token', device: 'phone');
      secure.failDeletes = true;
      await storage().readPairings();
      await storage().addPairing(again);

      expectPairings(await storage().readPairings(), [again], again);
      secure.failDeletes = false;
      expectPairings(await storage().readPairings(), [again], again);
      expect(secure.values.keys, [pairingsKey]);
    });

    test('that cannot be blanked leaves the list as it was', () async {
      secure.failDeletes = true;
      await storage().readPairings();
      secure.failWrites = true;

      await expectLater(storage().removePairing(aPairing), throwsException);
      secure.failWrites = false;

      expectPairings(await storage().readPairings(), [aPairing], aPairing);
    });

    test('is used when the list does not parse', () async {
      secure.values[pairingsKey] = 'nope';

      await expectMoved();
    });
  });

  test('a pairing made by an older app gone back to is added and is the active one', () async {
    await storage().addPairing(_other);
    secure.values[pairingKey] = _old;
    await (await preferences()).setString(lastViewKey, 'all');

    expectPairings(await storage().readPairings(), [_other, aPairing], aPairing);
    expect(secure.values.keys, [pairingsKey]);
    expect(await storage().lastView(aPairing.server), const AllView());
  });

  test('the list is one JSON value under one key, written once', () async {
    await storage().addPairing(aPairing);

    expect(secure.writes, 1);
    expect(jsonDecode(secure.values[pairingsKey]!), {
      'active': 'https://nudo.example',
      'servers': [
        {'server': 'https://nudo.example', 'token': 'secret', 'device': 'phone'},
      ],
    });
  });

  test('it adds, chooses and removes, one server at a time', () async {
    await storage().addPairing(aPairing);
    expectPairings(await storage().addPairing(_other), [aPairing, _other], _other);
    expectPairings(await storage().activatePairing(aPairing), [aPairing, _other], aPairing);
    expectPairings(await storage().removePairing(_other), [aPairing], aPairing);
    await storage().addPairing(_other);
    await storage().removePairing(_other);
    expectPairings(await storage().readPairings(), [aPairing], null);
  });

  test('pairing a server that is there replaces it', () async {
    await storage().addPairing(aPairing);
    await storage().addPairing(_other);
    const again = Pairing(server: 'HTTPS://Nudo.Example:443', token: 'new', device: 'phone 2');

    expectPairings(await storage().addPairing(again), [again, _other], again);
    // The token it replaced no longer removes it.
    expectPairings(await storage().removePairing(aPairing), [again, _other], again);
  });

  test('another port or path is another server', () {
    expect(serverKey('https://a.example:8443'), isNot(serverKey('https://a.example')));
    expect(serverKey('https://a.example/nudo'), isNot(serverKey('https://a.example')));
    expect(serverKey('https://a.example/nudo/'), serverKey('https://a.example/nudo'));
    expect(serverKey('http://a.example:80'), serverKey('http://a.example'));
  });

  test('changes made at once do not write over each other', () async {
    await Future.wait([storage().addPairing(aPairing), storage().addPairing(_other)]);

    expectPairings(await storage().readPairings(), [aPairing, _other], _other);
  });

  test('a list that cannot be read is an error, and nothing is written over it', () async {
    await storage().addPairing(aPairing);
    secure.failReads = true;

    await expectLater(storage().readPairings(), throwsException);
    await expectLater(storage().addPairing(_other), throwsException);
    secure.failReads = false;

    expectPairings(await storage().readPairings(), [aPairing], aPairing);
  });

  test('nothing stored, or what does not parse, is no pairing', () async {
    expectPairings(await storage().readPairings(), [], null);
    for (final raw in ['', 'nope', '[]', '{}', '{"servers":1}', '{"server":"s"}']) {
      secure.values[pairingsKey] = raw;
      secure.values[pairingKey] = raw;

      expectPairings(await storage().readPairings(), [], null);
    }
  });

  test('an entry that does not parse is left out, and the others stay', () async {
    secure.values[pairingsKey] =
        '{"active":"https://nudo.example","servers":[{"server":"s"},$_old]}';

    expectPairings(await storage().readPairings(), [aPairing], aPairing);
  });

  test('pairings left in the Keychain by a previous install are deleted', () async {
    SharedPreferences.setMockInitialValues({});
    secure.values[pairingKey] = _old;
    secure.values[pairingsKey] = '{"active":"https://nudo.example","servers":[$_old]}';

    expectPairings(await storage().readPairings(), [], null);

    expect(secure.values, isEmpty);
    expect((await preferences()).getBool(installedKey), isTrue);
  });

  test('a Keychain error is tried again', () async {
    await storage().addPairing(aPairing);
    secure.readErrors = 2;

    expectPairings(await storage().readPairings(), [aPairing], aPairing);
  });
}
