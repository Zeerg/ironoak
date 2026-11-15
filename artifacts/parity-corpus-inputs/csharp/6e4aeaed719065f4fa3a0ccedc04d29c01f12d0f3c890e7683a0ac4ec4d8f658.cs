
class A {
  void Sample() {
    using (var a = b) {
      return;
    }

    using (Stream a = File.OpenRead("a"), b = new BinaryReader(a)) {
      return;
    }

    using var a = new A();

    using (Object a = b) {
      return;
    }

    using (this) {
      return;
    }
  }
}

