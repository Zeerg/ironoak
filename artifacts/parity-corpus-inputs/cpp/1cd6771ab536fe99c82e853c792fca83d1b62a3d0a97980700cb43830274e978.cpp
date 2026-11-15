
T f() {
  if constexpr (std::is_pointer_v<T>)
    return *t;
  else
    return t;
}

