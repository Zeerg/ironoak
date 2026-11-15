#include "task_store.h"
#include "test_support.h"

#include <stdio.h>
#include <string.h>

int main(void)
{
    TaskStore store;
    unsigned int first = 0U;
    unsigned int second = 0U;
    size_t i;
    char long_title[TASK_TITLE_MAX + 2U];
    task_store_init(&store);
    CHECK(task_store_check(&store) == TASK_OK);
    CHECK(task_store_add(&store, "Write tests", "Ada", 2, &first) == TASK_OK);
    CHECK(task_store_add(&store, "Ship release", "Lin", 1, &second) == TASK_OK);
    CHECK(first == 1U && second == 2U && store.count == 2U);
    CHECK(task_store_set_done(&store, first, true) == TASK_OK);
    CHECK(task_store_find(&store, first)->done);
    CHECK(task_store_set_done(&store, first, false) == TASK_OK);
    CHECK(task_store_set_priority(&store, first, 5) == TASK_OK);
    CHECK(task_store_find(&store, first)->priority == 5);
    CHECK(task_store_remove(&store, first) == TASK_OK);
    CHECK(task_store_find(&store, first) == NULL);
    CHECK(store.items[0].id == second && store.next_id == 3U);
    CHECK(task_store_remove(&store, first) == TASK_NOT_FOUND);
    CHECK(task_store_set_done(&store, 99U, true) == TASK_NOT_FOUND);
    CHECK(task_store_add(&store, "", "Ada", 1, NULL) == TASK_INVALID);
    CHECK(task_store_add(&store, "  ", "Ada", 1, NULL) == TASK_INVALID);
    CHECK(task_store_add(&store, "bad\ntitle", "Ada", 1, NULL) == TASK_INVALID);
    CHECK(task_store_add(&store, "Title", "Ada", 0, NULL) == TASK_INVALID);
    CHECK(task_store_set_priority(&store, second, 6) == TASK_INVALID);
    memset(long_title, 'x', sizeof(long_title));
    long_title[sizeof(long_title) - 1U] = '\0';
    CHECK(task_store_add(&store, long_title, "Ada", 1, NULL) == TASK_INVALID);
    CHECK(store.count == 1U && store.next_id == 3U);
    for (i = store.count; i < TASK_CAPACITY; ++i) {
        CHECK(task_store_add(&store, "Bounded task", "Ada", 3, NULL) == TASK_OK);
    }
    CHECK(task_store_add(&store, "Overflow", "Ada", 1, NULL) == TASK_FULL);
    task_store_init(&store);
    store.next_id = TASK_ID_MAX;
    CHECK(task_store_add(&store, "Last ID", "Ada", 1, &first) == TASK_OK);
    CHECK(first == TASK_ID_MAX);
    CHECK(task_store_add(&store, "No wrap", "Ada", 1, NULL) == TASK_FULL);
    puts("task store checks complete");
    return 0;
}
