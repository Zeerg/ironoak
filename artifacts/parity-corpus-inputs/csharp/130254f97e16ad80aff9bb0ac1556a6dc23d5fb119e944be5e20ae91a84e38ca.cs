
class A
{
  public static bool operator true(A a) { return true; }
  bool operator false(A a) { return false; }
}

