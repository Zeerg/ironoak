
class A {
  void Sample() {
    foreach(int x in y)
      z += x;

    foreach(x in y)
      z += x;

    foreach(var (x, y) in z)
      q += x;

    for(int x = 0; x < 100; x++) {
      z += x;
    }

    for(;;) {
    }
  }
}

