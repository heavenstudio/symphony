#ifndef SYMPHONY_FACTORY_H
#define SYMPHONY_FACTORY_H
/* NUL-terminated UTF-8 arguments. Returned JSON is owned by Rust; free once below.
   The path names app-private SQLite. The caller serializes access. */
char *symphony_factory_call(const char *path, const char *request);
void symphony_factory_free(char *value);
#endif
