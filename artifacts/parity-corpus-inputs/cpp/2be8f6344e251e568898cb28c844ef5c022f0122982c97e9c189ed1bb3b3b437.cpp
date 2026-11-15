
struct A {
    auto operator<=>(A const &) = default;
    friend auto operator<=>(A const &, A const &) = default;
};

