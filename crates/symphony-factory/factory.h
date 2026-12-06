#ifndef SYMPHONY_FACTORY_H
#define SYMPHONY_FACTORY_H
/* NUL-terminated UTF-8 arguments. Returned JSON is owned by Rust; free once below.
   The path names app-private SQLite. Null arguments and invalid UTF-8 produce
   {"ok":false,"error":"..."}; success is {"ok":true,"value":...}.
   No panic unwinds into C. free accepts NULL; otherwise pass only an unfreed
   result of call, exactly once. Non-null arguments must be valid for the call. */
char *symphony_factory_call(const char *path, const char *request);
void symphony_factory_free(char *value);
#endif
