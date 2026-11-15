
struct S {
#ifdef _WIN32
  LONG f2;
#else
  uint32_t f2;
#endif
};

