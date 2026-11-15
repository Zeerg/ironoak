#include "task_store.h"

#include <string.h>

static bool text_valid(const char *text, size_t maximum)
{
    size_t i;
    bool visible = false;
    if (text == NULL) {
        return false;
    }
    for (i = 0U; i <= maximum; ++i) {
        unsigned char ch = (unsigned char)text[i];
        if (ch == 0U) {
            return i > 0U && visible;
        }
        if (ch < 32U || ch == 127U) {
            return false;
        }
        if (ch != (unsigned char)' ') {
            visible = true;
        }
    }
    return false;
}

void task_store_init(TaskStore *store)
{
    if (store != NULL) {
        memset(store, 0, sizeof(*store));
        store->next_id = 1U;
    }
}

TaskStatus task_store_check(const TaskStore *store)
{
    size_t i;
    size_t j;
    if (store == NULL || store->count > TASK_CAPACITY ||
        store->next_id == 0U || store->next_id > TASK_ID_MAX + 1U) {
        return TASK_INVALID;
    }
    for (i = 0U; i < store->count; ++i) {
        const Task *task = &store->items[i];
        if (task->id == 0U || task->id > TASK_ID_MAX || task->id >= store->next_id ||
            !text_valid(task->title, TASK_TITLE_MAX) ||
            !text_valid(task->owner, TASK_OWNER_MAX) ||
            task->priority < 1 || task->priority > 5) {
            return TASK_INVALID;
        }
        for (j = 0U; j < i; ++j) {
            if (store->items[j].id == task->id) {
                return TASK_INVALID;
            }
        }
    }
    return TASK_OK;
}

TaskStatus task_store_add(TaskStore *store, const char *title, const char *owner,
                          int priority, unsigned int *new_id)
{
    Task task;
    if (task_store_check(store) != TASK_OK || !text_valid(title, TASK_TITLE_MAX) ||
        !text_valid(owner, TASK_OWNER_MAX) || priority < 1 || priority > 5) {
        return TASK_INVALID;
    }
    if (store->count == TASK_CAPACITY || store->next_id > TASK_ID_MAX) {
        return TASK_FULL;
    }
    memset(&task, 0, sizeof(task));
    task.id = store->next_id;
    memcpy(task.title, title, strlen(title) + 1U);
    memcpy(task.owner, owner, strlen(owner) + 1U);
    task.priority = priority;
    store->items[store->count] = task;
    ++store->count;
    ++store->next_id;
    if (new_id != NULL) {
        *new_id = task.id;
    }
    return TASK_OK;
}

const Task *task_store_find(const TaskStore *store, unsigned int id)
{
    size_t i;
    if (task_store_check(store) != TASK_OK) {
        return NULL;
    }
    for (i = 0U; i < store->count; ++i) {
        if (store->items[i].id == id) {
            return &store->items[i];
        }
    }
    return NULL;
}

TaskStatus task_store_set_done(TaskStore *store, unsigned int id, bool done)
{
    size_t i;
    if (task_store_check(store) != TASK_OK) {
        return TASK_INVALID;
    }
    for (i = 0U; i < store->count; ++i) {
        if (store->items[i].id == id) {
            store->items[i].done = done;
            return TASK_OK;
        }
    }
    return TASK_NOT_FOUND;
}

TaskStatus task_store_set_priority(TaskStore *store, unsigned int id, int priority)
{
    size_t i;
    if (task_store_check(store) != TASK_OK || priority < 1 || priority > 5) {
        return TASK_INVALID;
    }
    for (i = 0U; i < store->count; ++i) {
        if (store->items[i].id == id) {
            store->items[i].priority = priority;
            return TASK_OK;
        }
    }
    return TASK_NOT_FOUND;
}

TaskStatus task_store_remove(TaskStore *store, unsigned int id)
{
    size_t i;
    if (task_store_check(store) != TASK_OK) {
        return TASK_INVALID;
    }
    for (i = 0U; i < store->count; ++i) {
        if (store->items[i].id == id) {
            size_t remaining = store->count - i - 1U;
            memmove(&store->items[i], &store->items[i + 1U], remaining * sizeof(Task));
            --store->count;
            memset(&store->items[store->count], 0, sizeof(Task));
            return TASK_OK;
        }
    }
    return TASK_NOT_FOUND;
}

const char *task_status_text(TaskStatus status)
{
    switch (status) {
        case TASK_OK: return "ok";
        case TASK_INVALID: return "invalid task or store";
        case TASK_FULL: return "task capacity or identifier limit reached";
        case TASK_NOT_FOUND: return "task not found";
        case TASK_NO_MEMORY: return "out of memory";
        case TASK_IO: return "file operation failed (output must not exist)";
        case TASK_BAD_JSON: return "invalid taskboard JSON";
        default: return "unknown error";
    }
}
