
global using A;
global using static A.B;

using A;
using B.C;
using global::E.F;
using G = H.I;
using static J.K;

using Point = (int x, int y);

extern alias A;

namespace Foo {
  using A;
}

namespace A {
  namespace B.C.D {
  }

  namespace E.F {
  }
}

