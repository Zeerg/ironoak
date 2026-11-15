
int Sample9(int a) {
  switch (a, a) {
    case (1, 1):
      return 1;
    default:
      return 0;
  }

  switch (A, B) {
      case (_, _) when !c:
        break;
  }

  switch (A) {
      case {Length: 2} when !c:
        break;
  }

  int i = 123;
  switch (i)
  {
      case int when i < 5:
          break;
  }
}

