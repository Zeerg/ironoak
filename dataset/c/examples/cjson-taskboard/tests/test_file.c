#include "task_file.h"
#include "test_support.h"

#include <stdio.h>
#include <string.h>

int main(void)
{
    FILE *file = tmpfile();
    TaskStore input;
    TaskStore output;
    CHECK(file != NULL);
    task_store_init(&input);
    task_store_init(&output);
    CHECK(task_store_add(&input, "Persist a task", "Ada", 2, NULL) == TASK_OK);
    CHECK(task_file_write(file, &input) == TASK_OK);
    CHECK(fseek(file, 0L, SEEK_SET) == 0);
    CHECK(task_file_read(file, &output) == TASK_OK);
    CHECK(output.count == 1U && strcmp(output.items[0].title, "Persist a task") == 0);
    CHECK(fclose(file) == 0);
    file = tmpfile();
    CHECK(file != NULL);
    CHECK(fputs("not JSON", file) >= 0);
    CHECK(fseek(file, 0L, SEEK_SET) == 0);
    CHECK(task_file_read(file, &output) == TASK_BAD_JSON);
    CHECK(output.count == 1U);
    CHECK(fclose(file) == 0);
    CHECK(task_file_read(NULL, &output) == TASK_INVALID);
    puts("file checks complete");
    return 0;
}
