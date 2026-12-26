/// The texts a field has saved, so that a late read of one of them is not taken for a change
/// made elsewhere: the task read that follows a save can land while the next one is on its
/// way, or after it.
class SentTexts {
  /// In the order they were sent, without the ones no read can bring any more.
  final _texts = <String>[];
  String? _confirmed;

  /// How many changes made elsewhere have been read.
  int get changes => _changes;
  var _changes = 0;

  void sending(String text) => _texts.add(text);

  void confirmed(String text) => _confirmed = text;

  /// The save of [text] failed: a read that brings it is what the server has.
  void failed(String text) {
    final index = _texts.lastIndexOf(text);
    if (index >= 0) _texts.removeAt(index);
  }

  /// Whether [text], just read, is a change made elsewhere.
  bool isChange(String text) {
    if (_texts.contains(text)) {
      // Once the last save has been read, nothing older can be.
      if (text == _confirmed) _texts.removeRange(0, _texts.indexOf(text));
      return false;
    }
    _texts.clear();
    _changes++;
    return true;
  }
}
