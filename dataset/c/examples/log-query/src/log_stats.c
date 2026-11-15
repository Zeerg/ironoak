#include "log_stats.h"

#include <limits.h>
#include <string.h>

void log_stats_init(LogStats *stats)
{
    memset(stats, 0, sizeof(*stats));
}

bool log_stats_add(LogStats *stats, const LogRecord *record)
{
    if ((unsigned int)record->level >= (unsigned int)LOG_LEVEL_COUNT ||
        stats->count == ULLONG_MAX || stats->levels[record->level] == ULLONG_MAX ||
        stats->total_ms > ULLONG_MAX - (unsigned long long)record->duration_ms) {
        return false;
    }
    if (stats->count == 0ULL || record->duration_ms < stats->minimum_ms) {
        stats->minimum_ms = record->duration_ms;
    }
    if (stats->count == 0ULL || record->duration_ms > stats->maximum_ms) {
        stats->maximum_ms = record->duration_ms;
    }
    ++stats->count;
    ++stats->levels[record->level];
    stats->total_ms += (unsigned long long)record->duration_ms;
    return true;
}

int log_stats_write(FILE *output, const LogStats *stats)
{
    double mean = stats->count == 0ULL ? 0.0 : (double)stats->total_ms / (double)stats->count;
    if (fprintf(output, "matched=%llu total_ms=%llu min_ms=%u max_ms=%u mean_ms=%.3f\n",
                stats->count, stats->total_ms, stats->minimum_ms, stats->maximum_ms, mean) < 0 ||
        fprintf(output, "DEBUG=%llu INFO=%llu WARN=%llu ERROR=%llu\n",
                stats->levels[LOG_DEBUG], stats->levels[LOG_INFO],
                stats->levels[LOG_WARN], stats->levels[LOG_ERROR]) < 0) {
        return -1;
    }
    return 0;
}
