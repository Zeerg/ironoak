
class A {
 private:
  class B : private C, public D {
  };

  B e, f;
};

