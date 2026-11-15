#include "csv.h"

#include <stdbool.h>
#include <string.h>

void csv_reader_init(CsvReader *reader, FILE *input)
{
    reader->input = input;
    reader->line = 1U;
    reader->error = "";
}

static CsvStatus invalid(CsvReader *reader, const char *message)
{
    reader->error = message;
    return CSV_INVALID;
}

static bool append(CsvRecord *record, size_t *length, int ch)
{
    if (*length == CSV_FIELD_MAX) {
        return false;
    }
    record->fields[record->count][*length] = (char)ch;
    ++*length;
    record->fields[record->count][*length] = '\0';
    return true;
}

CsvStatus csv_read(CsvReader *reader, CsvRecord *record)
{
    enum { FIELD_START, UNQUOTED, QUOTED, AFTER_QUOTE } state = FIELD_START;
    size_t length = 0U;
    size_t bytes = 0U;
    bool started = false;
    memset(record, 0, sizeof(*record));
    if (reader->input == NULL) {
        reader->error = "missing input stream";
        return CSV_IO;
    }
    /* A byte limit bounds each record, including malformed quoted records. */
    while (bytes <= CSV_RECORD_MAX) {
        int ch = fgetc(reader->input);
        if (ch == EOF) {
            if (ferror(reader->input)) {
                reader->error = "input read failed";
                return CSV_IO;
            }
            if (state == QUOTED) {
                return invalid(reader, "unterminated quoted field");
            }
            if (!started) {
                return CSV_END;
            }
            ++record->count;
            return CSV_ROW;
        }
        ++bytes;
        started = true;
        if (bytes > CSV_RECORD_MAX) {
            return invalid(reader, "record byte limit exceeded");
        }
        if (ch == 0) {
            return invalid(reader, "NUL byte in CSV");
        }
        if (state == QUOTED) {
            if (ch == '"') {
                state = AFTER_QUOTE;
            } else {
                if (ch == '\n') {
                    ++reader->line;
                }
                if (!append(record, &length, ch)) {
                    return invalid(reader, "field length limit exceeded");
                }
            }
            continue;
        }
        if (state == AFTER_QUOTE && ch == '"') {
            if (!append(record, &length, ch)) {
                return invalid(reader, "field length limit exceeded");
            }
            state = QUOTED;
            continue;
        }
        if (ch == ',' || ch == '\n' || ch == '\r') {
            if (ch == '\r') {
                int next = fgetc(reader->input);
                if (next != '\n') {
                    if (ferror(reader->input)) {
                        reader->error = "input read failed";
                        return CSV_IO;
                    }
                    return invalid(reader, "CR must be followed by LF");
                }
                ++bytes;
                if (bytes > CSV_RECORD_MAX) {
                    return invalid(reader, "record byte limit exceeded");
                }
            }
            ++record->count;
            if (ch != ',') {
                ++reader->line;
                return CSV_ROW;
            }
            if (record->count == CSV_MAX_FIELDS) {
                return invalid(reader, "field count limit exceeded");
            }
            length = 0U;
            state = FIELD_START;
        } else if (state == AFTER_QUOTE) {
            return invalid(reader, "unexpected byte after closing quote");
        } else if (ch == '"') {
            if (state != FIELD_START) {
                return invalid(reader, "quote inside unquoted field");
            }
            state = QUOTED;
        } else {
            state = UNQUOTED;
            if (!append(record, &length, ch)) {
                return invalid(reader, "field length limit exceeded");
            }
        }
    }
    return invalid(reader, "record byte limit exceeded");
}

int csv_write(FILE *output, const CsvRecord *record)
{
    size_t i;
    if (record->count == 0U || record->count > CSV_MAX_FIELDS) {
        return -1;
    }
    for (i = 0U; i < record->count; ++i) {
        size_t j;
        if ((i > 0U && fputc(',', output) == EOF) || fputc('"', output) == EOF) {
            return -1;
        }
        for (j = 0U; j <= CSV_FIELD_MAX && record->fields[i][j] != '\0'; ++j) {
            unsigned char ch = (unsigned char)record->fields[i][j];
            if (j == CSV_FIELD_MAX || (ch == (unsigned char)'"' && fputc('"', output) == EOF) ||
                fputc((int)ch, output) == EOF) {
                return -1;
            }
        }
        if (fputc('"', output) == EOF) {
            return -1;
        }
    }
    return fputc('\n', output) == EOF ? -1 : 0;
}
