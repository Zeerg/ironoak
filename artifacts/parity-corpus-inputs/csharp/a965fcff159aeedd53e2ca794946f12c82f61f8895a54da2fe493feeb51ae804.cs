
class A {
  public event EventHandler<T> SomeEvent { add { } remove { } }
}

struct A {
  public event EventHandler<T> SomeEvent { add { } remove { } }
}

class A {
  public event EventHandler SomeEvent { add => addSomething(); remove => removeSomething(); }
}

