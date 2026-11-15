
struct S {
  int f;

  S() : f(0) {}

 private:
  int getF1() const { return f; }
  int getF2() const try { throw 1; } catch (...) { return f; }
};

