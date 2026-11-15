
class A {
  void Sample() {
    checked {
      return;
    }

    unchecked {
      return;
    }

    lock (this) {
      return;
    }

    yield return 1;
    yield break;
  }
}

