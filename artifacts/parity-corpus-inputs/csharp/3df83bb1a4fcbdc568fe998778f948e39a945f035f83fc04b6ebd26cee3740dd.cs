
void b() {
  var r = operation switch {
      1 => "one",
      2 => "two",
      _ => "more"
  };

  var t = obj.Parent.Parent switch {
    A(S.G) { Parent: A { Parent: B baseProperty } } => baseProperty.Type,
    _ => null,
  };
}

