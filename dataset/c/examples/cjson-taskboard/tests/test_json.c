#include "task_json.h"
#include "test_support.h"

#include <stdio.h>
#include <string.h>

int main(void)
{
    static const char *const invalid[] = {
        "{}", "[]", "null", "{\"version\":1,\"next_id\":1,\"tasks\":[]} trailing",
        "{\"version\":1,\"version\":1,\"next_id\":1,\"tasks\":[]}",
        "{\"version\":2,\"next_id\":1,\"tasks\":[]}",
        "{\"version\":1,\"next_id\":1.5,\"tasks\":[]}",
        "{\"version\":1,\"next_id\":1e99,\"tasks\":[]}",
        "{\"version\":1,\"next_id\":1,\"tasks\":[{\"id\":1,\"title\":\"x\",\"owner\":\"a\",\"priority\":1,\"done\":false}]}",
        "{\"version\":1,\"next_id\":2,\"tasks\":[{\"id\":1,\"title\":\"x\\u0000y\",\"owner\":\"a\",\"priority\":1,\"done\":false}]}",
        "{\"version\":1,\"next_id\":2,\"tasks\":[{\"id\":1,\"title\":\"x\",\"owner\":\"a\",\"priority\":1,\"done\":0}]}",
        "{\"version\":1,\"next_id\":2,\"tasks\":[{\"id\":1,\"title\":\"x\",\"owner\":\"a\",\"priority\":1,\"done\":false},{\"id\":1,\"title\":\"y\",\"owner\":\"b\",\"priority\":2,\"done\":true}]}"
    };
    const char unordered[] = "{\"version\":1,\"next_id\":10,\"tasks\":[{\"id\":9,\"title\":\"Nine\",\"owner\":\"a\",\"priority\":1,\"done\":false},{\"id\":2,\"title\":\"Two\",\"owner\":\"b\",\"priority\":2,\"done\":true}]}";
    TaskStore original;
    TaskStore parsed;
    unsigned int id = 0U;
    char *text = NULL;
    size_t i;
    task_store_init(&original);
    task_store_init(&parsed);
    CHECK(task_store_add(&original, "Quote: \" and slash: \\", "Ada", 3, &id) == TASK_OK);
    CHECK(task_store_set_done(&original, id, true) == TASK_OK);
    CHECK(task_json_export(&original, &text) == TASK_OK);
    CHECK(task_json_import(&parsed, text, strlen(text)) == TASK_OK);
    task_json_free(text);
    CHECK(parsed.count == original.count && parsed.next_id == original.next_id);
    CHECK(strcmp(parsed.items[0].title, original.items[0].title) == 0);
    CHECK(parsed.items[0].done && parsed.items[0].priority == 3);
    for (i = 0U; i < sizeof(invalid) / sizeof(invalid[0]); ++i) {
        CHECK(task_json_import(&parsed, invalid[i], strlen(invalid[i])) == TASK_BAD_JSON);
        CHECK(parsed.count == 1U && parsed.items[0].done);
    }
    CHECK(task_json_import(&parsed, unordered, strlen(unordered)) == TASK_OK);
    CHECK(parsed.items[0].id == 9U && parsed.items[1].id == 2U && parsed.next_id == 10U);
    CHECK(task_store_add(&parsed, "Ten", "c", 4, &id) == TASK_OK && id == 10U);
    CHECK(task_json_import(&parsed, "{}\0x", 4U) == TASK_BAD_JSON);
    puts("JSON round-trip and validation checks complete");
    return 0;
}
