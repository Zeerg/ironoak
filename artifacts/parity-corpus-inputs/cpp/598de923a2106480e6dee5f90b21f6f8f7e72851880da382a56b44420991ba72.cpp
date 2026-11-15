
template <typename... Args> void negateValues(Args... args) {
  ((std::cout << !args << " "), ...);
}

