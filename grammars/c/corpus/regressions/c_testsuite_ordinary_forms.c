/*
 * Minimal regression forms distilled from c-testsuite cases 00008, 00010,
 * 00017-00019, 00025, 00038, 00042-00044, and 00050.
 * Source provenance: simple-cc/scc, commit
 * 355356a9836e487939cf5e98b5332a63e5264e27.
 * This fixture does not copy the original test bodies.
 */
struct S1 {
    int a;
    int b;
};

struct S2 {
    int a;
    int b;
    union {
        int c;
        int d;
    };
    struct S1 s;
};

struct Node {
    int value;
    struct Node *next;
};

struct Hfa {
    float a, b, c, d;
    double e, f;
    long double g, h;
    unsigned flags : 3, mode : 2;
};

union Scalar {
    int i;
    double d;
};

int takes_string(char *);

struct S2 aggregate = {1, 2, 3, {4, 5}};

int c_testsuite_regressions(void) {
    struct Local;
    struct Local {
        int value;
    } local = {2};
    struct {
        int value;
    } anonymous = {1};
    struct Node node = {1, 0};
    char *text = "text";
    int size = sizeof aggregate;
    do size--;
    while (size > 0);
    goto done;
    size = 1;
done:
    return node.value + text[0] + local.value + anonymous.value;
}
