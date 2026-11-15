#include "task_file.h"
#include "task_json.h"

#include <stdlib.h>
#include <string.h>

TaskStatus task_file_read(FILE *input, TaskStore *store)
{
    char *buffer;
    size_t length;
    TaskStatus status;
    if (input == NULL || store == NULL) {
        return TASK_INVALID;
    }
    buffer = malloc(TASK_JSON_MAX_BYTES + 1U);
    if (buffer == NULL) {
        return TASK_NO_MEMORY;
    }
    length = fread(buffer, 1U, TASK_JSON_MAX_BYTES + 1U, input);
    if (ferror(input)) {
        status = TASK_IO;
    } else if (length > TASK_JSON_MAX_BYTES) {
        status = TASK_BAD_JSON;
    } else {
        status = task_json_import(store, buffer, length);
    }
    free(buffer);
    return status;
}

TaskStatus task_file_write(FILE *output, const TaskStore *store)
{
    char *text = NULL;
    TaskStatus status;
    size_t length;
    if (output == NULL) {
        return TASK_INVALID;
    }
    status = task_json_export(store, &text);
    if (status != TASK_OK) {
        return status;
    }
    length = strlen(text);
    if (fwrite(text, 1U, length, output) != length || fputc('\n', output) == EOF ||
        fflush(output) == EOF) {
        status = TASK_IO;
    }
    task_json_free(text);
    return status;
}

TaskStatus task_file_load(const char *path, TaskStore *store)
{
    FILE *input;
    TaskStatus status;
    if (path == NULL || store == NULL) {
        return TASK_INVALID;
    }
    input = fopen(path, "rb");
    if (input == NULL) {
        return TASK_IO;
    }
    status = task_file_read(input, store);
    if (fclose(input) != 0) {
        status = TASK_IO;
    }
    return status;
}

TaskStatus task_file_save_new(const char *path, const TaskStore *store)
{
    FILE *output;
    TaskStatus status;
    if (path == NULL || task_store_check(store) != TASK_OK) {
        return TASK_INVALID;
    }
    output = fopen(path, "wbx");
    if (output == NULL) {
        return TASK_IO;
    }
    status = task_file_write(output, store);
    if (fclose(output) != 0) {
        status = TASK_IO;
    }
    return status;
}
