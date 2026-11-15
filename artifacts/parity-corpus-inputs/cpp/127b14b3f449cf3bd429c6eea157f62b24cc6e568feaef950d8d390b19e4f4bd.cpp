
auto f = [&](int x) -> bool {
  return true;
};

auto f = [x, y](int z) {
  return false;
};

auto f = [] {
  return false;
};

auto f = [] <typename T> () {
  return T();
};

auto f = [] <typename T> requires Hashable<T> {
  return T();
};

auto f = [... args = std::forward<Args>(args)](auto &&func) mutable {
  return std::invoke(std::forward<decltype(func)>(func), std::forward<Args>(args)...);
};

auto f = [&arg, &...etc = etc] {};

auto f = [=, *this, &args...] {};

