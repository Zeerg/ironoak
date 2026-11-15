
class MyClass {
  public:
    int memberFunction(int value) {
        return value * 2;
    }
};

int main() {
    void (MyClass::*member_function_ptr)(int);
    MyClass obj;

    member_function_ptr = &MyClass::memberFunction;

    (obj.*member_function_ptr)(42); // 84

    this->Base::f();

    return 0;
}

