#include "task_json.h"
#include "cJSON.h"

#include <stdlib.h>
#include <string.h>

static bool exact_keys(const cJSON *object, const char *const *keys, size_t count)
{
    const cJSON *item;
    size_t seen = 0U;
    size_t i;
    if (!cJSON_IsObject(object)) {
        return false;
    }
    for (item = object->child; item != NULL; item = item->next) {
        bool found = false;
        if (item->string == NULL) {
            return false;
        }
        for (i = 0U; i < count; ++i) {
            if (strcmp(item->string, keys[i]) == 0) {
                size_t bit = (size_t)1U << i;
                if ((seen & bit) != 0U) {
                    return false;
                }
                seen |= bit;
                found = true;
                break;
            }
        }
        if (!found) {
            return false;
        }
    }
    return seen == (((size_t)1U << count) - 1U);
}

static bool integer_value(const cJSON *item, unsigned int minimum,
                          unsigned int maximum, unsigned int *value)
{
    double number;
    if (!cJSON_IsNumber(item)) {
        return false;
    }
    number = item->valuedouble;
    /* These comparisons reject NaN and infinity before the integer conversion. */
    if (!(number >= (double)minimum && number <= (double)maximum)) {
        return false;
    }
    *value = (unsigned int)number;
    return number == (double)*value;
}

static bool has_nul_escape(const char *text, size_t length)
{
    size_t i;
    for (i = 0U; i < length; ++i) {
        if (text[i] == '\\' && i + 1U < length) {
            if (length - i >= 6U && memcmp(text + i, "\\u0000", 6U) == 0) {
                return true;
            }
            ++i;
        }
    }
    return false;
}

TaskStatus task_json_import(TaskStore *store, const char *text, size_t length)
{
    static const char *const root_keys[] = {"version", "next_id", "tasks"};
    static const char *const task_keys[] = {"id", "title", "owner", "priority", "done"};
    TaskStore parsed;
    cJSON *root;
    const cJSON *tasks;
    const cJSON *item;
    char *copy;
    unsigned int version;
    unsigned int next_id;
    unsigned int ids[TASK_CAPACITY];
    TaskStatus result = TASK_BAD_JSON;
    if (store == NULL || text == NULL || length == 0U || length > TASK_JSON_MAX_BYTES ||
        memchr(text, '\0', length) != NULL || has_nul_escape(text, length)) {
        return TASK_BAD_JSON;
    }
    copy = malloc(length + 1U);
    if (copy == NULL) {
        return TASK_NO_MEMORY;
    }
    memcpy(copy, text, length);
    copy[length] = '\0';
    root = cJSON_ParseWithLengthOpts(copy, length + 1U, NULL, 1);
    free(copy);
    if (root == NULL) {
        return TASK_BAD_JSON;
    }
    task_store_init(&parsed);
    if (!exact_keys(root, root_keys, 3U) ||
        !integer_value(cJSON_GetObjectItemCaseSensitive(root, "version"), 1U, 1U, &version) ||
        !integer_value(cJSON_GetObjectItemCaseSensitive(root, "next_id"), 1U,
                       TASK_ID_MAX + 1U, &next_id)) {
        goto finish;
    }
    tasks = cJSON_GetObjectItemCaseSensitive(root, "tasks");
    if (!cJSON_IsArray(tasks) || cJSON_GetArraySize(tasks) > (int)TASK_CAPACITY) {
        goto finish;
    }
    /* Validate each task with the same rules as an interactive addition. */
    for (item = tasks->child; item != NULL; item = item->next) {
        const cJSON *title = cJSON_GetObjectItemCaseSensitive(item, "title");
        const cJSON *owner = cJSON_GetObjectItemCaseSensitive(item, "owner");
        const cJSON *done = cJSON_GetObjectItemCaseSensitive(item, "done");
        unsigned int id;
        unsigned int priority;
        if (!exact_keys(item, task_keys, 5U) || !cJSON_IsString(title) ||
            !cJSON_IsString(owner) || !cJSON_IsBool(done) ||
            !integer_value(cJSON_GetObjectItemCaseSensitive(item, "id"), 1U, TASK_ID_MAX, &id) ||
            !integer_value(cJSON_GetObjectItemCaseSensitive(item, "priority"), 1U, 5U, &priority)) {
            goto finish;
        }
        /* Generated IDs keep the temporary store valid during construction. */
        if (task_store_add(&parsed, title->valuestring, owner->valuestring,
                           (int)priority, NULL) != TASK_OK) {
            goto finish;
        }
        ids[parsed.count - 1U] = id;
        parsed.items[parsed.count - 1U].done = cJSON_IsTrue(done) != 0;
    }
    {
        size_t index;
        for (index = 0U; index < parsed.count; ++index) {
            parsed.items[index].id = ids[index];
        }
    }
    parsed.next_id = next_id;
    if (task_store_check(&parsed) != TASK_OK) {
        goto finish;
    }
    *store = parsed;
    result = TASK_OK;
finish:
    cJSON_Delete(root);
    return result;
}

TaskStatus task_json_export(const TaskStore *store, char **text)
{
    cJSON *root;
    cJSON *tasks;
    size_t i;
    if (text == NULL) {
        return TASK_INVALID;
    }
    *text = NULL;
    if (task_store_check(store) != TASK_OK) {
        return TASK_INVALID;
    }
    root = cJSON_CreateObject();
    if (root == NULL) {
        return TASK_NO_MEMORY;
    }
    tasks = cJSON_AddArrayToObject(root, "tasks");
    if (tasks == NULL || cJSON_AddNumberToObject(root, "version", 1.0) == NULL ||
        cJSON_AddNumberToObject(root, "next_id", (double)store->next_id) == NULL) {
        cJSON_Delete(root);
        return TASK_NO_MEMORY;
    }
    for (i = 0U; i < store->count; ++i) {
        const Task *task = &store->items[i];
        cJSON *item = cJSON_CreateObject();
        if (item == NULL) {
            cJSON_Delete(root);
            return TASK_NO_MEMORY;
        }
        if (cJSON_AddNumberToObject(item, "id", (double)task->id) == NULL ||
            cJSON_AddStringToObject(item, "title", task->title) == NULL ||
            cJSON_AddStringToObject(item, "owner", task->owner) == NULL ||
            cJSON_AddNumberToObject(item, "priority", (double)task->priority) == NULL ||
            cJSON_AddBoolToObject(item, "done", task->done ? 1 : 0) == NULL ||
            !cJSON_AddItemToArray(tasks, item)) {
            cJSON_Delete(item);
            cJSON_Delete(root);
            return TASK_NO_MEMORY;
        }
    }
    *text = cJSON_PrintUnformatted(root);
    cJSON_Delete(root);
    return *text == NULL ? TASK_NO_MEMORY : TASK_OK;
}

void task_json_free(char *text)
{
    cJSON_free(text);
}
