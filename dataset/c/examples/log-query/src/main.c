#include "log_stats.h"

#include <string.h>

#define LOG_MAX_ROWS 1000000U

static void usage(FILE *output)
{
    fputs("Usage: log-query --input FILE [--min-level DEBUG|INFO|WARN|ERROR]\n"
          "                 [--service NAME] [--contains TEXT] [--stats]\n"
          "                 [--since YYYY-MM-DDTHH:MM:SSZ] [--until TIMESTAMP]\n"
          "All filters combine. Time bounds are inclusive. Input order is preserved.\n", output);
}

static int query(FILE *input, const LogFilter *filter, bool statistics)
{
    CsvReader reader;
    CsvRecord csv;
    CsvStatus status;
    LogStats stats;
    size_t rows = 0U;
    csv_reader_init(&reader, input);
    log_stats_init(&stats);
    status = csv_read(&reader, &csv);
    if (status != CSV_ROW || !log_header_valid(&csv)) {
        fprintf(stderr, "log-query: expected timestamp,level,service,duration_ms,message header\n");
        return 1;
    }
    if (!statistics && csv_write(stdout, &csv) != 0) {
        return 1;
    }
    while ((status = csv_read(&reader, &csv)) == CSV_ROW) {
        LogRecord record;
        const char *error = "";
        ++rows;
        if (rows > LOG_MAX_ROWS) {
            fprintf(stderr, "log-query: row limit exceeded\n");
            return 1;
        }
        if (!log_record_parse(&csv, &record, &error)) {
            fprintf(stderr, "log-query: record %zu: %s\n", rows, error);
            return 1;
        }
        if (log_record_matches(&record, filter)) {
            if (!log_stats_add(&stats, &record)) {
                fprintf(stderr, "log-query: statistics overflow\n");
                return 1;
            }
            if (!statistics && csv_write(stdout, &csv) != 0) {
                return 1;
            }
        }
    }
    if (status != CSV_END) {
        fprintf(stderr, "log-query: line %zu: %s\n", reader.line, reader.error);
        return 1;
    }
    if (statistics && log_stats_write(stdout, &stats) != 0) {
        return 1;
    }
    return fflush(stdout) == EOF ? 1 : 0;
}

int main(int argc, char **argv)
{
    LogFilter filter = {LOG_DEBUG, NULL, NULL, NULL, NULL};
    const char *path = NULL;
    bool statistics = false;
    FILE *input;
    int i;
    int result;
    if (argc == 2 && strcmp(argv[1], "--help") == 0) {
        usage(stdout);
        return 0;
    }
    for (i = 1; i < argc; ++i) {
        const char *option = argv[i];
        const char *value;
        if (strcmp(option, "--stats") == 0) {
            statistics = true;
            continue;
        }
        if (i + 1 >= argc) {
            usage(stderr);
            return 2;
        }
        ++i;
        value = argv[i];
        if (strcmp(option, "--input") == 0) {
            path = value;
        } else if (strcmp(option, "--min-level") == 0) {
            if (!log_level_parse(value, &filter.minimum)) {
                fprintf(stderr, "log-query: invalid level\n");
                return 2;
            }
        } else if (strcmp(option, "--service") == 0) {
            if (!log_service_valid(value)) {
                fprintf(stderr, "log-query: invalid service name\n");
                return 2;
            }
            filter.service = value;
        } else if (strcmp(option, "--contains") == 0) {
            filter.contains = value;
        } else if (strcmp(option, "--since") == 0 || strcmp(option, "--until") == 0) {
            if (!log_timestamp_valid(value)) {
                fprintf(stderr, "log-query: invalid UTC timestamp\n");
                return 2;
            }
            if (strcmp(option, "--since") == 0) {
                filter.since = value;
            } else {
                filter.until = value;
            }
        } else {
            fprintf(stderr, "log-query: unknown option: %s\n", option);
            return 2;
        }
    }
    if (path == NULL || (filter.since != NULL && filter.until != NULL &&
                        strcmp(filter.since, filter.until) > 0)) {
        usage(stderr);
        return 2;
    }
    input = fopen(path, "rb");
    if (input == NULL) {
        fprintf(stderr, "log-query: cannot open input\n");
        return 1;
    }
    result = query(input, &filter, statistics);
    if (fclose(input) != 0) {
        result = 1;
    }
    return result;
}
