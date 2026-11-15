
T1 a = b < c > d;
T2 e = f<T3>(g);
int a = std::get<0>(t);
if (x.y < z) break; // Not a template missing a '>'
if (x.y < x->y && x.y > 50) break;
if (x.foo < 0 || bar >= 1) break;
if (x.Base::foo < 0 || bar >= 1) {
  bool i = x.Base::foo < 0 || 1 > (5); // No way to tell
}

