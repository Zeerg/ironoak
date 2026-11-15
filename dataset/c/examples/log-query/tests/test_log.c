#include "log_record.h"
#include "test_support.h"

#include <stdio.h>
#include <string.h>

int main(void)
{
    CsvRecord csv = {{{0}}, 5U};
    LogRecord record;
    LogFilter filter = {LOG_WARN, "api", "retry", "2024-02-29T12:00:00Z", "2024-02-29T12:00:00Z"};
    const char *error;
    CHECK(log_timestamp_valid("2024-02-29T12:00:00Z"));
    CHECK(log_timestamp_valid("2000-02-29T23:59:59Z"));
    CHECK(!log_timestamp_valid("1900-02-29T00:00:00Z"));
    CHECK(!log_timestamp_valid("2024-04-31T00:00:00Z"));
    CHECK(!log_timestamp_valid("2024-02-29T24:00:00Z"));
    CHECK(!log_timestamp_valid("2024-02-29"));
    CHECK(log_service_valid("api.worker-1"));
    CHECK(!log_service_valid("bad service"));
    strcpy(csv.fields[0], "2024-02-29T12:00:00Z");
    strcpy(csv.fields[1], "WARN");
    strcpy(csv.fields[2], "api");
    strcpy(csv.fields[3], "200");
    strcpy(csv.fields[4], "retry, queued");
    CHECK(log_record_parse(&csv, &record, &error));
    CHECK(record.duration_ms == 200U && record.level == LOG_WARN);
    CHECK(log_record_matches(&record, &filter));
    filter.minimum = LOG_ERROR;
    CHECK(!log_record_matches(&record, &filter));
    filter.minimum = LOG_DEBUG;
    filter.contains = "missing";
    CHECK(!log_record_matches(&record, &filter));
    strcpy(csv.fields[3], "-1");
    CHECK(!log_record_parse(&csv, &record, &error));
    strcpy(csv.fields[3], "1000001");
    CHECK(!log_record_parse(&csv, &record, &error));
    strcpy(csv.fields[3], "999999999999999999999999999999999");
    CHECK(!log_record_parse(&csv, &record, &error));
    strcpy(csv.fields[3], "0");
    CHECK(log_record_parse(&csv, &record, &error));
    puts("log validation and filter checks complete");
    return 0;
}
