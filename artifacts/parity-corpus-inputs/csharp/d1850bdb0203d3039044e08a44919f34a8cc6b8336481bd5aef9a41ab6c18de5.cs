
class A {
  private int GetBack(int b) {
    return b;
  }

  void Accept<T>(T accept) {
  }

  void Accept<T>(T accept) where T: new() {
  }

  void Accept<T1, T2>(T1 accept, T2 from)
    where T1: new()
    where T2: T1, new() {
  }

  void HasAnOut(out int a) {
  }

  void HasAnIn(in int a) {
  }

  void HasARef(ref int a) {
  }

  void M(this ref int a) { }
  void M(this scoped ref int a) { }

  void Keywords(int from, string partial) {
  }

  void Default(int a = 5) {
  }

  static int Static(int b) {
    return b;
  }

  public readonly double Add => x + y;

  DIn dIn = (ref readonly int p) => { };

  public int Zero(params int[]? ints) => 0;
}

class A : ISomething {
  int ISomething.GetBack(int b) {
    return b;
  }
}

ref struct S {
    void M(scoped ref System.Span<int> p) {
        scoped ref System.Span<int> i = ref p;
        scoped System.Span<int> j = p;
    }
}

