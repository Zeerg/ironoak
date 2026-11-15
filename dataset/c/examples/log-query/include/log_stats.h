#ifndef LOG_QUERY_STATS_H
#define LOG_QUERY_STATS_H

#include "log_record.h"

typedef struct {
    unsigned long long count;
    unsigned long long total_ms;
    unsigned long long levels[LOG_LEVEL_COUNT];
    unsigned int minimum_ms;
    unsigned int maximum_ms;
} LogStats;

void log_stats_init(LogStats *stats);
bool log_stats_add(LogStats *stats, const LogRecord *record);
int log_stats_write(FILE *output, const LogStats *stats);

#endif
