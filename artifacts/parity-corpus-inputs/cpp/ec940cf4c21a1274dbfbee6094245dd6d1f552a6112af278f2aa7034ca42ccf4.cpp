
#ifndef DEFINE1
int j;
#elifndef DEFINE2
int k;
#endif

#ifdef DEFINE2
ssize_t b;
#elifdef DEFINE3
ssize_t c;
#else
int b;
#endif

