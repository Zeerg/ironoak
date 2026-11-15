#include "csv.h"
#include "test_support.h"

#include <stdio.h>
#include <string.h>

static FILE *text_file(const char *text)
{
    FILE *file = tmpfile();
    if (file != NULL && (fputs(text, file) == EOF || fseek(file, 0L, SEEK_SET) != 0)) {
        (void)fclose(file);
        return NULL;
    }
    return file;
}

int main(void)
{
    static const char *const bad[] = {"a,\"unterminated", "a\"b,c\n", "\"a\"oops,b\n", "a\rb", "1,2,3,4,5,6,7,8,9\n"};
    FILE *file = text_file("a,\"b,c\",\"say \"\"yes\"\"\",\"two\nlines\",\r\nlast,row");
    CsvReader reader;
    CsvRecord row;
    CsvRecord copy;
    size_t i;
    CHECK(file != NULL);
    csv_reader_init(&reader, file);
    CHECK(csv_read(&reader, &row) == CSV_ROW && row.count == 5U);
    CHECK(strcmp(row.fields[1], "b,c") == 0);
    CHECK(strcmp(row.fields[2], "say \"yes\"") == 0);
    CHECK(strcmp(row.fields[3], "two\nlines") == 0 && row.fields[4][0] == '\0');
    CHECK(reader.line == 3U);
    CHECK(csv_read(&reader, &row) == CSV_ROW && row.count == 2U);
    CHECK(strcmp(row.fields[0], "last") == 0);
    CHECK(csv_read(&reader, &row) == CSV_END);
    CHECK(fclose(file) == 0);
    for (i = 0U; i < sizeof(bad) / sizeof(bad[0]); ++i) {
        file = text_file(bad[i]);
        CHECK(file != NULL);
        csv_reader_init(&reader, file);
        CHECK(csv_read(&reader, &row) == CSV_INVALID);
        CHECK(fclose(file) == 0);
    }
    file = tmpfile();
    CHECK(file != NULL);
    for (i = 0U; i <= CSV_FIELD_MAX; ++i) {
        CHECK(fputc('x', file) != EOF);
    }
    CHECK(fseek(file, 0L, SEEK_SET) == 0);
    csv_reader_init(&reader, file);
    CHECK(csv_read(&reader, &row) == CSV_INVALID);
    CHECK(fclose(file) == 0);
    file = text_file("\"quoted,field\",\"line\nend\"\n");
    CHECK(file != NULL);
    csv_reader_init(&reader, file);
    CHECK(csv_read(&reader, &row) == CSV_ROW);
    CHECK(fclose(file) == 0);
    file = tmpfile();
    CHECK(file != NULL && csv_write(file, &row) == 0);
    CHECK(fseek(file, 0L, SEEK_SET) == 0);
    csv_reader_init(&reader, file);
    CHECK(csv_read(&reader, &copy) == CSV_ROW);
    CHECK(copy.count == row.count && strcmp(copy.fields[1], row.fields[1]) == 0);
    CHECK(fclose(file) == 0);
    puts("CSV checks complete");
    return 0;
}
