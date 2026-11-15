#ifndef TASK_STORE_H
#define TASK_STORE_H

#include <stdbool.h>
#include <stddef.h>

#define TASK_CAPACITY 128U
#define TASK_TITLE_MAX 120U
#define TASK_OWNER_MAX 48U
#define TASK_ID_MAX 1000000000U

typedef enum {
    TASK_OK = 0,
    TASK_INVALID,
    TASK_FULL,
    TASK_NOT_FOUND,
    TASK_NO_MEMORY,
    TASK_IO,
    TASK_BAD_JSON
} TaskStatus;

typedef struct {
    unsigned int id;
    char title[TASK_TITLE_MAX + 1U];
    char owner[TASK_OWNER_MAX + 1U];
    int priority;
    bool done;
} Task;

typedef struct {
    Task items[TASK_CAPACITY];
    size_t count;
    unsigned int next_id;
} TaskStore;

void task_store_init(TaskStore *store);
TaskStatus task_store_check(const TaskStore *store);
TaskStatus task_store_add(TaskStore *store, const char *title, const char *owner,
                          int priority, unsigned int *new_id);
const Task *task_store_find(const TaskStore *store, unsigned int id);
TaskStatus task_store_set_done(TaskStore *store, unsigned int id, bool done);
TaskStatus task_store_set_priority(TaskStore *store, unsigned int id, int priority);
TaskStatus task_store_remove(TaskStore *store, unsigned int id);
const char *task_status_text(TaskStatus status);

#endif
