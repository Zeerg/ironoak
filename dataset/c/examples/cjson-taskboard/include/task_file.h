#ifndef TASK_FILE_H
#define TASK_FILE_H

#include <stdio.h>
#include "task_store.h"

TaskStatus task_file_read(FILE *input, TaskStore *store);
TaskStatus task_file_write(FILE *output, const TaskStore *store);
TaskStatus task_file_load(const char *path, TaskStore *store);
/* C11 exclusive creation prevents replacement of an existing snapshot. */
TaskStatus task_file_save_new(const char *path, const TaskStore *store);

#endif
