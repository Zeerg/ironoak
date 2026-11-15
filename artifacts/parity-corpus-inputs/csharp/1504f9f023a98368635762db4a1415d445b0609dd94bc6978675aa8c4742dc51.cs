
public struct F<T> where T:struct {}

public struct F<T> where T: new() {}

readonly public struct A : ISomething { }

private struct F<T1,T2> where T1 : I1, I2, new() where T2 : I2 { }

ref struct Test { }

struct NoBody;

private struct NoBodyWithPrimary(int g);
