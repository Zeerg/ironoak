#ifndef TASK_JSON_H
#define TASK_JSON_H

#include "task_store.h"

#define TASK_JSON_MAX_BYTES (1024U * 1024U)

/* Import replaces the store only after the complete document passes validation. */
TaskStatus task_json_import(TaskStore *store, const char *text, size_t length);
/* The caller releases a successful result with task_json_free. */
TaskStatus task_json_export(const TaskStore *store, char **text);
void task_json_free(char *text);

#endif
