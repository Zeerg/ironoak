#include "task_file.h"

#include <errno.h>
#include <stdlib.h>
#include <string.h>

static void usage(FILE *output)
{
    fputs("Usage:\n"
          "  taskboard init OUTPUT\n"
          "  taskboard list INPUT [all|open|done]\n"
          "  taskboard stats INPUT\n"
          "  taskboard export INPUT\n"
          "  taskboard import INPUT OUTPUT\n"
          "  taskboard add INPUT OUTPUT TITLE OWNER PRIORITY\n"
          "  taskboard done|reopen|remove INPUT OUTPUT ID\n"
          "  taskboard priority INPUT OUTPUT ID PRIORITY\n"
          "Outputs are new snapshots. Existing files are never replaced.\n", output);
}

static bool parse_number(const char *text, unsigned int maximum, unsigned int *value)
{
    unsigned long number;
    char *end = NULL;
    size_t i;
    if (text == NULL || text[0] == '\0') {
        return false;
    }
    for (i = 0U; text[i] != '\0'; ++i) {
        if (text[i] < '0' || text[i] > '9') {
            return false;
        }
    }
    errno = 0;
    number = strtoul(text, &end, 10);
    if (errno != 0 || end == text || *end != '\0' || number == 0UL ||
        number > (unsigned long)maximum) {
        return false;
    }
    *value = (unsigned int)number;
    return true;
}

static int failure(TaskStatus status)
{
    fprintf(stderr, "taskboard: %s\n", task_status_text(status));
    return 1;
}

static int list_tasks(const TaskStore *store, const char *filter)
{
    size_t i;
    if (strcmp(filter, "all") != 0 && strcmp(filter, "open") != 0 && strcmp(filter, "done") != 0) {
        return failure(TASK_INVALID);
    }
    puts("id\tstate\tpriority\towner\ttitle");
    for (i = 0U; i < store->count; ++i) {
        const Task *task = &store->items[i];
        if ((strcmp(filter, "open") == 0 && task->done) ||
            (strcmp(filter, "done") == 0 && !task->done)) {
            continue;
        }
        printf("%u\t%s\t%d\t%s\t%s\n", task->id, task->done ? "done" : "open",
               task->priority, task->owner, task->title);
    }
    return ferror(stdout) ? failure(TASK_IO) : 0;
}

int main(int argc, char **argv)
{
    TaskStore store;
    TaskStatus status;
    const char *command;
    unsigned int id = 0U;
    unsigned int priority = 0U;
    if (argc == 2 && strcmp(argv[1], "--help") == 0) {
        usage(stdout);
        return 0;
    }
    if (argc < 3) {
        usage(stderr);
        return 2;
    }
    command = argv[1];
    task_store_init(&store);
    if (strcmp(command, "init") == 0 && argc == 3) {
        status = task_file_save_new(argv[2], &store);
        return status == TASK_OK ? 0 : failure(status);
    }
    if (!((strcmp(command, "list") == 0 && (argc == 3 || argc == 4)) ||
          ((strcmp(command, "stats") == 0 || strcmp(command, "export") == 0) && argc == 3) ||
          (strcmp(command, "import") == 0 && argc == 4) ||
          (strcmp(command, "add") == 0 && argc == 7) ||
          ((strcmp(command, "done") == 0 || strcmp(command, "reopen") == 0 ||
            strcmp(command, "remove") == 0) && argc == 5) ||
          (strcmp(command, "priority") == 0 && argc == 6))) {
        usage(stderr);
        return 2;
    }
    status = task_file_load(argv[2], &store);
    if (status != TASK_OK) {
        return failure(status);
    }
    if (strcmp(command, "list") == 0) {
        return list_tasks(&store, argc == 4 ? argv[3] : "all");
    }
    if (strcmp(command, "stats") == 0) {
        size_t i;
        size_t done = 0U;
        for (i = 0U; i < store.count; ++i) {
            if (store.items[i].done) {
                ++done;
            }
        }
        printf("total=%zu open=%zu done=%zu next_id=%u\n", store.count, store.count - done,
               done, store.next_id);
        return ferror(stdout) ? failure(TASK_IO) : 0;
    }
    if (strcmp(command, "export") == 0) {
        status = task_file_write(stdout, &store);
        return status == TASK_OK ? 0 : failure(status);
    }
    if (strcmp(command, "add") == 0) {
        if (!parse_number(argv[6], 5U, &priority)) {
            return failure(TASK_INVALID);
        }
        status = task_store_add(&store, argv[4], argv[5], (int)priority, &id);
    } else if (strcmp(command, "import") != 0) {
        if (!parse_number(argv[4], TASK_ID_MAX, &id)) {
            return failure(TASK_INVALID);
        }
        if (strcmp(command, "remove") == 0) {
            status = task_store_remove(&store, id);
        } else if (strcmp(command, "priority") == 0) {
            if (!parse_number(argv[5], 5U, &priority)) {
                return failure(TASK_INVALID);
            }
            status = task_store_set_priority(&store, id, (int)priority);
        } else {
            status = task_store_set_done(&store, id, strcmp(command, "done") == 0);
        }
    }
    if (status != TASK_OK) {
        return failure(status);
    }
    status = task_file_save_new(argv[3], &store);
    if (status != TASK_OK) {
        return failure(status);
    }
    printf("saved %zu tasks\n", store.count);
    return ferror(stdout) ? failure(TASK_IO) : 0;
}
