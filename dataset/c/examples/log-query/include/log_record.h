#ifndef LOG_QUERY_RECORD_H
#define LOG_QUERY_RECORD_H

#include <stdbool.h>
#include "csv.h"

typedef enum { LOG_DEBUG = 0, LOG_INFO, LOG_WARN, LOG_ERROR, LOG_LEVEL_COUNT } LogLevel;

typedef struct {
    char timestamp[21];
    LogLevel level;
    char service[64];
    unsigned int duration_ms;
    char message[CSV_FIELD_MAX + 1U];
} LogRecord;

typedef struct {
    LogLevel minimum;
    const char *service;
    const char *contains;
    const char *since;
    const char *until;
} LogFilter;

bool log_header_valid(const CsvRecord *csv);
bool log_record_parse(const CsvRecord *csv, LogRecord *record, const char **error);
bool log_level_parse(const char *text, LogLevel *level);
const char *log_level_name(LogLevel level);
bool log_timestamp_valid(const char *text);
bool log_service_valid(const char *text);
bool log_record_matches(const LogRecord *record, const LogFilter *filter);

#endif
