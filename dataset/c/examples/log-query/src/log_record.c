#include "log_record.h"

#include <errno.h>
#include <stdlib.h>
#include <string.h>

bool log_level_parse(const char *text, LogLevel *level)
{
    int i;
    if (text == NULL || level == NULL) {
        return false;
    }
    for (i = (int)LOG_DEBUG; i < (int)LOG_LEVEL_COUNT; ++i) {
        if (strcmp(text, log_level_name((LogLevel)i)) == 0) {
            *level = (LogLevel)i;
            return true;
        }
    }
    return false;
}

const char *log_level_name(LogLevel level)
{
    switch (level) {
        case LOG_DEBUG: return "DEBUG";
        case LOG_INFO: return "INFO";
        case LOG_WARN: return "WARN";
        case LOG_ERROR: return "ERROR";
        default: return "INVALID";
    }
}

static int two_digits(const char *text)
{
    return (text[0] - '0') * 10 + text[1] - '0';
}

bool log_timestamp_valid(const char *text)
{
    static const int month_days[] = {31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31};
    size_t i;
    int year;
    int month;
    int day;
    int maximum;
    if (text == NULL || strlen(text) != 20U || text[4] != '-' || text[7] != '-' ||
        text[10] != 'T' || text[13] != ':' || text[16] != ':' || text[19] != 'Z') {
        return false;
    }
    for (i = 0U; i < 19U; ++i) {
        if (i == 4U || i == 7U || i == 10U || i == 13U || i == 16U) {
            continue;
        }
        if (text[i] < '0' || text[i] > '9') {
            return false;
        }
    }
    year = two_digits(text) * 100 + two_digits(text + 2);
    month = two_digits(text + 5);
    day = two_digits(text + 8);
    if (year == 0 || month < 1 || month > 12 || day < 1 ||
        two_digits(text + 11) > 23 || two_digits(text + 14) > 59 || two_digits(text + 17) > 59) {
        return false;
    }
    maximum = month_days[month - 1];
    if (month == 2 && year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)) {
        ++maximum;
    }
    return day <= maximum;
}

bool log_service_valid(const char *text)
{
    size_t i;
    if (text == NULL || text[0] == '\0' || strlen(text) > 63U) {
        return false;
    }
    for (i = 0U; text[i] != '\0'; ++i) {
        char ch = text[i];
        if (!((ch >= 'a' && ch <= 'z') || (ch >= 'A' && ch <= 'Z') ||
              (ch >= '0' && ch <= '9') || ch == '.' || ch == '_' || ch == '-')) {
            return false;
        }
    }
    return true;
}

bool log_header_valid(const CsvRecord *csv)
{
    static const char *const fields[] = {"timestamp", "level", "service", "duration_ms", "message"};
    size_t i;
    if (csv->count != 5U) {
        return false;
    }
    for (i = 0U; i < 5U; ++i) {
        if (strcmp(csv->fields[i], fields[i]) != 0) {
            return false;
        }
    }
    return true;
}

bool log_record_parse(const CsvRecord *csv, LogRecord *record, const char **error)
{
    LogRecord parsed;
    const char *duration;
    unsigned long number;
    char *end = NULL;
    size_t i;
    memset(&parsed, 0, sizeof(parsed));
    *error = "expected five fields";
    if (csv->count != 5U) {
        return false;
    }
    *error = "invalid UTC timestamp";
    if (!log_timestamp_valid(csv->fields[0])) {
        return false;
    }
    *error = "invalid level (use DEBUG, INFO, WARN, ERROR)";
    if (!log_level_parse(csv->fields[1], &parsed.level)) {
        return false;
    }
    *error = "invalid service name";
    if (!log_service_valid(csv->fields[2])) {
        return false;
    }
    *error = "duration must be an integer from 0 to 1000000";
    duration = csv->fields[3];
    if (duration[0] == '\0') {
        return false;
    }
    for (i = 0U; duration[i] != '\0'; ++i) {
        if (duration[i] < '0' || duration[i] > '9') {
            return false;
        }
    }
    errno = 0;
    number = strtoul(duration, &end, 10);
    if (errno != 0 || end == duration || *end != '\0' || number > 1000000UL) {
        return false;
    }
    *error = "message must not be empty";
    if (csv->fields[4][0] == '\0') {
        return false;
    }
    memcpy(parsed.timestamp, csv->fields[0], sizeof(parsed.timestamp));
    memcpy(parsed.service, csv->fields[2], strlen(csv->fields[2]) + 1U);
    memcpy(parsed.message, csv->fields[4], strlen(csv->fields[4]) + 1U);
    parsed.duration_ms = (unsigned int)number;
    *record = parsed;
    *error = "";
    return true;
}

bool log_record_matches(const LogRecord *record, const LogFilter *filter)
{
    return record->level >= filter->minimum &&
        (filter->service == NULL || strcmp(record->service, filter->service) == 0) &&
        (filter->contains == NULL || strstr(record->message, filter->contains) != NULL) &&
        (filter->since == NULL || strcmp(record->timestamp, filter->since) >= 0) &&
        (filter->until == NULL || strcmp(record->timestamp, filter->until) <= 0);
}
