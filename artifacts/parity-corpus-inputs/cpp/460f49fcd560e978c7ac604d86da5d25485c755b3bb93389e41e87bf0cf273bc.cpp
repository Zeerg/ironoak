
void foo(T *t) {
recur:
  t = t->next();
  if (t) goto recur;
}

