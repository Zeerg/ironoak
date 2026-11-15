
[type: Obsolete]
class A<[typevar: B] TC>
{
  [field:JsonIgnore]
  [property: JsonIgnore]
  public int D { get; set; }

  [method: Obsolete]
  [return: MaybeNull]
  public void E([param: AllowNull] int f) { }

  [event: Obsolete]
  public event EventHandler OnG;
}

