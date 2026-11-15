#ifndef LOG_QUERY_CSV_H
#define LOG_QUERY_CSV_H

#include <stddef.h>
#include <stdio.h>

#define CSV_MAX_FIELDS 8U
#define CSV_FIELD_MAX 255U
#define CSV_RECORD_MAX 8192U

typedef struct {
    char fields[CSV_MAX_FIELDS][CSV_FIELD_MAX + 1U];
    size_t count;
} CsvRecord;

typedef struct {
    FILE *input;
    size_t line;
    const char *error;
} CsvReader;

typedef enum { CSV_ROW, CSV_END, CSV_INVALID, CSV_IO } CsvStatus;

void csv_reader_init(CsvReader *reader, FILE *input);
CsvStatus csv_read(CsvReader *reader, CsvRecord *record);
int csv_write(FILE *output, const CsvRecord *record);

#endif
