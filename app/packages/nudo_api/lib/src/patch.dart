/// One field of a patch whose JSON tells three things apart (`Option<Option<T>>` in the
/// server): leave it ([Keep]), clear it ([Clear], written `null`) or set it ([SetValue]).
sealed class Patch<T> {
  const Patch();

  /// Leave the field as it is: the key is left out of the JSON.
  const factory Patch.keep() = Keep<T>;

  /// Clear the field: the key is `null`.
  const factory Patch.clear() = Clear<T>;

  /// Give the field a value.
  const factory Patch.set(T value) = SetValue<T>;

  /// Reads [key] of [json]: absent is keep, `null` is clear, anything else is set.
  static Patch<T> read<T, J extends Object>(
    Map<String, dynamic> json,
    String key,
    T Function(J) decode,
  ) {
    if (!json.containsKey(key)) return Patch<T>.keep();
    final value = json[key];
    return value == null ? Patch<T>.clear() : Patch<T>.set(decode(value as J));
  }

  /// Writes [key] into [json] unless this is [Keep].
  void writeTo<J extends Object>(Map<String, dynamic> json, String key, J Function(T) encode) {
    switch (this) {
      case Keep<T>():
        break;
      case Clear<T>():
        json[key] = null;
      case SetValue<T>(:final value):
        json[key] = encode(value);
    }
  }
}

final class Keep<T> extends Patch<T> {
  const Keep();

  @override
  bool operator ==(Object other) => other is Keep<T>;

  @override
  int get hashCode => (Keep<T>).hashCode;
}

final class Clear<T> extends Patch<T> {
  const Clear();

  @override
  bool operator ==(Object other) => other is Clear<T>;

  @override
  int get hashCode => (Clear<T>).hashCode;
}

final class SetValue<T> extends Patch<T> {
  const SetValue(this.value);

  final T value;

  @override
  bool operator ==(Object other) => other is SetValue<T> && other.value == value;

  @override
  int get hashCode => Object.hash(SetValue<T>, value);
}
