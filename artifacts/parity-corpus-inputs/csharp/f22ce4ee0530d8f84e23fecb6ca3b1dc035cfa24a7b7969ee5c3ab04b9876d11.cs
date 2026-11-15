
(string a, bool b) c = default;
A<B> a = null;
int x = 0;
(x, int y) = point;
var result = list.Select(c => (c.f1, c.f2)).Where(t => t.f2 == 1);

class A {
  int Sample() {
    return 1;
  }

  void Sample2() {
    return;
  }

  void Sample3() {
    while (true) break;
    while (false) continue;
  }

  void Sample4() {
    throw;
    throw ex;
  }

  void Sample5() {
    do { } while (true);
  }

  void Sample6() {
    goto end;
    end:
      return;
  }

  int Sample7() {
    if (true) return 1;
    else return 0;
  }

  int Sample8() {
    switch (1) {
      case 1:
      case 2:
        return 1;
      default:
        return 0;
    }
  }

  M(out (int a, int b) c);

  void M() {
    (bool a, bool b) M2() {
      return (true, false);
    }
  }
}

