#include "log_stats.h"
#include "test_support.h"

#include <limits.h>
#include <stdio.h>
#include <string.h>

int main(void)
{
    LogStats stats;
    LogRecord record = {{0}, LOG_INFO, {0}, 10U, {0}};
    char line[256];
    FILE *file = tmpfile();
    CHECK(file != NULL);
    log_stats_init(&stats);
    CHECK(log_stats_write(file, &stats) == 0);
    CHECK(fseek(file, 0L, SEEK_SET) == 0);
    CHECK(fgets(line, (int)sizeof(line), file) != NULL);
    CHECK(strstr(line, "matched=0") != NULL && strstr(line, "mean_ms=0.000") != NULL);
    CHECK(fclose(file) == 0);
    CHECK(log_stats_add(&stats, &record));
    record.level = LOG_ERROR;
    record.duration_ms = 30U;
    CHECK(log_stats_add(&stats, &record));
    CHECK(stats.count == 2ULL && stats.total_ms == 40ULL);
    CHECK(stats.minimum_ms == 10U && stats.maximum_ms == 30U);
    CHECK(stats.levels[LOG_INFO] == 1ULL && stats.levels[LOG_ERROR] == 1ULL);
    stats.total_ms = ULLONG_MAX;
    CHECK(!log_stats_add(&stats, &record));
    CHECK(stats.count == 2ULL && stats.total_ms == ULLONG_MAX);
    stats.total_ms = 40ULL;
    stats.count = ULLONG_MAX;
    CHECK(!log_stats_add(&stats, &record));
    puts("statistics checks complete");
    return 0;
}
