#include <stddef.h>
#include <stdint.h>
typedef unsigned long size_t;
typedef unsigned char uint8_t;
#define MAX_ITEMS 64

enum Status {
    STATUS_OK = 0,
    STATUS_ERR = 1,
};

struct Buffer {
    uint8_t *data;
    size_t len;
    size_t cap;
};

static int buffer_push(struct Buffer *buf, uint8_t byte) {
    if (buf == NULL || buf->len >= buf->cap) {
        return STATUS_ERR;
    }
    buf->data[buf->len++] = byte;
    return STATUS_OK;
}

int main(void) {
    uint8_t storage[64] = { 0, 1, 2 };
    struct Buffer buf = { .data = storage, .len = 3, .cap = sizeof(storage) };
    for (size_t i = 0; i < 4; i++) {
        if (buffer_push(&buf, (uint8_t)(i + 10)) != STATUS_OK) {
            break;
        }
    }
    do {
        buf.len--;
    } while (buf.len > 3);
    switch (buf.len) {
    case 3:
        return (int)buf.data[0];
    default:
        return STATUS_ERR;
    }
}
