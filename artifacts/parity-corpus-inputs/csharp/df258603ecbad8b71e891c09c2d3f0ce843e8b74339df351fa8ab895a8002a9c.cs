
public class F {}

public class F : object, IAlpha, IOmega { }

public partial class F<T> {}

internal class F<in T1, out T2> {}

public class F<T> where T:struct {}

public class F<T> where T:unmanaged {}

public class F<T> where T:class?, notnull, Mine? {}

public class F<T> where T: new() {}

public class F<T> where T: I, new() {}

private class F<T1,T2> where T1 : I1, I2, new() where T2 : I2 { }

class Foo {
  public Foo() {}

  // expression bodied constructor
  public Foo(string name) => Name = name;

  // static constructor
  static Foo() {}
  static extern Foo() {}
  extern static Foo() {}

  // extern destructor
  extern ~Foo() {}

  // expression bodied destructor
  ~Foo() => DoSomething();

  // constants
  private const int a = 1;
  const string b = $"hello";

  // indexer
  public bool this[int index] {
    get { return a; }
    set { a = value; }
  }

  // expression bodied indexer
  public bool this[int index] => a[index];

  public string this[int index]
  {
    get => a[index];
    set => a[index] = value;
  }

  public int this[params string[] arguments] {
    get { return 1; }
  }

  B.C d() {
    return null;
  }
}

class Bar(int a, int b) {
  int add() {
    return a + b;
  }
}

// unicode class name
class Ωµ {
  B.C d() {
    return null;
  }
}

// file scoped class
file class A {}

class Baz(int a, int b) : Bar(a, b) { }

public class NoBody;

private class NoBodyPrimary(int a, int b);

public class NoBodyPrimaryWithBase(int x) : Base(x);

