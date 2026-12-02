//! The tokens the usage module's tests build, shared by the tests of each reader of a transcript
//! ([`super::transcript`], [`super::pi`]).

use super::Tokens;

/// The tokens of `calls` calls: `input` read neither from nor into the cache, `five` and `hour`
/// written to it for five minutes and for an hour, `read` read from it, `output` out.
pub(super) fn tokens(
    input: u64,
    five: u64,
    hour: u64,
    read: u64,
    output: u64,
    calls: u64,
) -> Tokens {
    Tokens {
        input,
        cache_write_5m: five,
        cache_write_1h: hour,
        cache_read: read,
        output,
        calls,
    }
}
