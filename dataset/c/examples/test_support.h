#ifndef DATASET_C_TEST_SUPPORT_H
#define DATASET_C_TEST_SUPPORT_H

#include <stdio.h>

/* Checks remain enabled in Release builds, unlike standard assert. */
#define CHECK(test) do { \
    if (!(test)) { \
        fprintf(stderr, "%s:%d: %s\n", __FILE__, __LINE__, #test); \
        return 1; \
    } \
} while (0)

#endif
