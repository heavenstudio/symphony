//! A statement as the store sends it: its PostgreSQL text ([`super::postgres`]), with what it does
//! said beside it. A store call names it ([`Statement::from`] a [`Pg`]).
//!
//! What a statement does is said by the store and read from no text. The call that sends it says
//! whether it writes: [`super::Store::transact`] sends a write, behind the schema's guard, and a
//! call that reads says so ([`super::Store::read`], [`super::Store::read_together`]), so a write
//! that forgets to is guarded all the same. The statement says whether it puts a line on a thread,
//! which its callbacks then hear ([`Statement::posting`]), which tables of an additive step it
//! names, which the guard refuses on a board without that step ([`Statement::naming`]), and which
//! it reads only where the board has them, which the guard lets it write without
//! ([`Statement::reading_where_present`]).
//!
//! A debug build, every test's, holds each statement it sends to the additive steps' tables its
//! text names, and each it reads only where present to the test and the writes its text has
//! ([`Statement::disagreement`]), so every store test walks every statement it sends: one whose
//! declaration disagrees is refused before anything is sent, naming its line.

use super::postgres::Pg;

/// A statement's PostgreSQL text and what it does.
pub(super) struct Statement<'a> {
    pub postgres: Pg<'a>,
    /// Whether it puts a line on a thread ([`super::postgres::logged`]), which a write's callbacks
    /// then hear.
    pub posts: bool,
    /// The tables of the build's additive steps it names ([`crate::schema::ADDED`]): a write naming
    /// one is refused on a board without its step.
    pub names: &'static [&'static str],
    /// The tables of the build's additive steps it reads only where the board has them, and writes
    /// none of: they take no step, so a board without one is written all the same.
    pub present: &'static [&'static str],
}

/// What a statement's text reads a table only where present behind: `to_regclass('TABLE')`, null
/// where the board has no such table ([`Statement::reading_where_present`]).
pub(super) const PRESENT: &str = "to_regclass";

/// The verbs that write a table, each as the words before the table's name: a table read only
/// where present is written by none of them ([`Statement::disagreement`]).
const WRITING: [&str; 5] = [
    "INSERT INTO",
    "UPDATE",
    "DELETE FROM",
    "MERGE INTO",
    "TRUNCATE",
];

/// The statement `postgres`, which posts no line and names no additive step's table until it says
/// so.
impl<'a> From<Pg<'a>> for Statement<'a> {
    fn from(postgres: Pg<'a>) -> Statement<'a> {
        Statement {
            postgres,
            posts: false,
            names: &[],
            present: &[],
        }
    }
}

impl<'a> Statement<'a> {
    /// It puts a line on a thread.
    pub fn posting(self) -> Self {
        self.posting_when(true)
    }

    /// It puts a line on a thread when `posts`: a statement whose parts are chosen by the call.
    pub fn posting_when(mut self, posts: bool) -> Self {
        self.posts = posts;
        self
    }

    /// It names `tables`, each defined by an additive step ([`crate::schema::ADDED`]).
    pub fn naming(mut self, tables: &'static [&'static str]) -> Self {
        self.names = tables;
        self
    }

    /// It reads `tables`, each defined by an additive step, only where the board has them, and
    /// writes none of them: a board without the step is written as one where the table is empty,
    /// its write taking no step for them ([`crate::schema::Steps`]). Its text reads each behind
    /// `to_regclass('TABLE')` ([`PRESENT`]); of that a debug build holds only that the text has the
    /// test and writes the table by none of [`WRITING`] ([`Statement::disagreement`]).
    pub fn reading_where_present(mut self, tables: &'static [&'static str]) -> Self {
        self.present = tables;
        self
    }

    /// Its text, each part as it is sent. A read of lists gives none.
    pub fn postgres_text(&self) -> Vec<&str> {
        match &self.postgres {
            Pg::Read(text) | Pg::Simple(text) | Pg::Within(_, text) => vec![text.as_ref()],
            Pg::Script(block, answer) => std::iter::once(block.as_ref())
                .chain(answer.as_deref())
                .collect(),
            Pg::Listed(_) => Vec::new(),
        }
    }

    /// How the additive steps' tables it says it names, or reads where present, disagree with
    /// its text, by a store whose additive steps define `added` (each table with its step): none
    /// where they agree. It names a table of `added` where its text has the table's name as a word
    /// ([`crate::schema::needs`]). Of one it reads where present it holds only that its text has
    /// `to_regclass('TABLE')` somewhere ([`PRESENT`]), not that the reads are behind it, and writes
    /// it by none of [`WRITING`] ([`written`]). A table it says it names or reads where present
    /// that is none of `added` is no step this store would refuse it for, and is not compared.
    pub fn disagreement(&self, added: &[(String, i64)]) -> Option<String> {
        let texts = self.postgres_text();
        let writes: Vec<(&str, &str)> = texts.iter().flat_map(|text| written(text)).collect();
        let (mut declared, mut named, mut untested) = (Vec::new(), Vec::new(), Vec::new());
        let (mut writing, mut phrases) = (Vec::new(), Vec::new());
        for (table, _) in added {
            let present = self.present.contains(&table.as_str());
            if present || self.names.contains(&table.as_str()) {
                declared.push(table.as_str());
            }
            let one = [(table.clone(), 1)];
            if texts
                .iter()
                .any(|text| crate::schema::needs(text, &one).is_some())
            {
                named.push(table.as_str());
            }
            let test = format!("{PRESENT}('{table}')");
            if present && !texts.iter().any(|text| text.contains(&test)) {
                untested.push(table.as_str());
            }
            let by = writes
                .iter()
                .find(|(_, name)| table.eq_ignore_ascii_case(name));
            if let (true, Some((verb, _))) = (present, by) {
                writing.push(table.as_str());
                phrases.push(format!("{verb} {table}"));
            }
        }
        if declared != named {
            return Some(format!(
                "names the added tables {declared:?}, and its text names {named:?}"
            ));
        }
        if !untested.is_empty() {
            return Some(format!(
                "reads the added tables {untested:?} where present, and its text tests none of \
                 them by {PRESENT}('TABLE')"
            ));
        }
        (!writing.is_empty()).then(|| {
            format!(
                "reads the added tables {writing:?} where present, and its text writes them: {}",
                phrases.join(", ")
            )
        })
    }
}

/// The tables `text` writes, each with the verb of [`WRITING`] it writes it by: a word right after
/// the verb's words, in any case, past `ONLY` and a schema's name and its dot, and after `TRUNCATE`
/// past `TABLE` and each of its list. A double quote is no part of a word; any other character not
/// an ASCII letter, a digit or `_` is a word of its own, and a space none.
fn written(text: &str) -> Vec<(&'static str, &str)> {
    let words = words(text);
    let is = |at: usize, word: &str| words.get(at).is_some_and(|w| w.eq_ignore_ascii_case(word));
    let mut written = Vec::new();
    for at in 0..words.len() {
        for verb in WRITING {
            let said = verb
                .split(' ')
                .enumerate()
                .all(|(i, word)| is(at + i, word));
            if !said {
                continue;
            }
            let mut next = at + verb.split(' ').count();
            let truncating = verb == "TRUNCATE";
            if truncating && is(next, "TABLE") {
                next += 1;
            }
            loop {
                if is(next, "ONLY") {
                    next += 1;
                }
                if is(next + 1, ".") {
                    next += 2;
                }
                let Some(name) = words.get(next) else { break };
                written.push((verb, *name));
                next += 1;
                if is(next, "*") {
                    next += 1;
                }
                if !(truncating && is(next, ",")) {
                    break;
                }
                next += 1;
            }
        }
    }
    written
}

/// `text`'s words as [`written`] reads them.
fn words(text: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let length = if first.is_ascii_alphanumeric() || first == '_' {
            (rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))).unwrap_or(rest.len())
        } else {
            first.len_utf8()
        };
        if !(first.is_whitespace() || first == '"') {
            words.push(&rest[..length]);
        }
        rest = &rest[length..];
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A store's additive steps: `fixture_tag` defined by its first, `fixture_mark` by its second.
    fn added() -> Vec<(String, i64)> {
        vec![("fixture_tag".into(), 1), ("fixture_mark".into(), 2)]
    }

    #[test]
    fn a_statements_text_is_each_part_it_sends_and_a_read_of_lists_has_none() {
        let texts = |postgres: Pg<'static>| -> Vec<String> {
            let statement = Statement::from(postgres);
            (statement.postgres_text().into_iter())
                .map(str::to_owned)
                .collect()
        };
        assert_eq!(texts(Pg::read("v->'slug'")), ["v->'slug'"]);
        assert_eq!(texts(Pg::Simple("SELECT 1;".into())), ["SELECT 1;"]);
        assert_eq!(
            texts(Pg::Within(5, "BEGIN NULL; END".into())),
            ["BEGIN NULL; END"]
        );
        assert_eq!(texts(Pg::script("BEGIN NULL; END")), ["BEGIN NULL; END"]);
        assert_eq!(
            texts(Pg::script_then("BEGIN NULL; END", "v->'slug'")),
            ["BEGIN NULL; END", "v->'slug'"]
        );
        let none: [&str; 0] = [];
        assert_eq!(
            texts(super::super::postgres::listed("t", "task", "slug")),
            none
        );
    }

    #[test]
    fn a_statement_posts_and_names_only_what_it_says() {
        let plain = || Statement::from(Pg::read("NULL"));
        assert!(!plain().posts && plain().names.is_empty());
        assert!(plain().posting().posts);
        assert!(!plain().posting().posting_when(false).posts);
        assert!(plain().posting_when(true).posts);
        let named = plain().posting().naming(&["setting"]);
        assert!(named.posts);
        assert_eq!(named.names, ["setting"]);
        assert!(named.present.is_empty());
        let present = plain().reading_where_present(&["setting"]);
        assert!(!present.posts && present.names.is_empty());
        assert_eq!(present.present, ["setting"]);
    }

    #[test]
    fn a_statement_that_says_the_added_tables_its_text_names_agrees_with_it() {
        let added = added();
        let agrees = |statement: Statement| statement.disagreement(&added);
        let write = || Statement::from(Pg::script("UPDATE counter SET last = 1;"));
        assert_eq!(agrees(write()), None);
        // A table of a step, in any case, quoted or not, in any part of its text.
        assert_eq!(
            agrees(
                Statement::from(Pg::script("INSERT INTO \"fixture_tag\" VALUES (1);"))
                    .naming(&["fixture_tag"])
            ),
            None
        );
        assert_eq!(
            agrees(
                Statement::from(Pg::script_then(
                    "UPDATE counter SET last = 1;",
                    "(SELECT 1 FROM FIXTURE_MARK)"
                ))
                .naming(&["fixture_mark"])
            ),
            None
        );
        // Both of a store's steps, said in either order.
        let both_tables = || {
            Statement::from(Pg::script(
                "UPDATE fixture_tag SET v = 1; UPDATE fixture_mark SET v = 1;",
            ))
        };
        assert_eq!(
            agrees(both_tables().naming(&["fixture_mark", "fixture_tag"])),
            None
        );
        assert_eq!(
            agrees(both_tables().naming(&["fixture_tag", "fixture_mark"])),
            None
        );
        // A table no step of this store defines is not compared: a store of an older build's
        // steps, which would not refuse the write for it.
        assert_eq!(write().naming(&["fixture_tag"]).disagreement(&[]), None);
        assert_eq!(agrees(write().naming(&["setting"])), None);
        // A read of lists has no text to read a table from.
        assert_eq!(
            agrees(Statement::from(super::super::postgres::listed(
                "t", "task", "slug"
            ))),
            None
        );
    }

    #[test]
    fn a_table_read_where_present_is_declared_and_its_text_has_its_to_regclass_test() {
        let added = added();
        let tested = |read: &str| {
            Statement::from(Pg::script(format!(
                "IF to_regclass('fixture_tag') IS NOT NULL THEN {read} END IF;"
            )))
        };
        let read = || tested("PERFORM 1 FROM fixture_tag;");
        assert_eq!(
            read()
                .reading_where_present(&["fixture_tag"])
                .disagreement(&added),
            None
        );
        // Said as a table it names, it agrees as well: its write takes the step, as one that
        // reads it everywhere would.
        assert_eq!(read().naming(&["fixture_tag"]).disagreement(&added), None);
        // Beside a table it names, in its answer as in its block.
        let both = Statement::from(Pg::script_then(
            "IF to_regclass('fixture_tag') IS NOT NULL THEN PERFORM 1 FROM fixture_tag; END IF; \
             UPDATE fixture_mark SET v = 1;",
            "(SELECT 1)",
        ));
        assert_eq!(
            both.naming(&["fixture_mark"])
                .reading_where_present(&["fixture_tag"])
                .disagreement(&added),
            None
        );
        let answered = Statement::from(Pg::script_then(
            "PERFORM 1;",
            "CASE WHEN to_regclass('fixture_tag') IS NULL THEN 0 \
             ELSE (SELECT count(*) FROM fixture_tag) END",
        ));
        assert_eq!(
            answered
                .reading_where_present(&["fixture_tag"])
                .disagreement(&added),
            None
        );
        // A table no step of this store defines is not compared, tested or not.
        let plain = || Statement::from(Pg::script("UPDATE counter SET last = 1;"));
        assert_eq!(
            plain()
                .reading_where_present(&["fixture_tag"])
                .disagreement(&[]),
            None
        );
        assert_eq!(
            plain()
                .reading_where_present(&["setting"])
                .disagreement(&added),
            None
        );
    }

    #[test]
    fn a_table_read_where_present_whose_to_regclass_test_its_text_lacks_is_said() {
        let added = added();
        let says = |statement: Statement| statement.disagreement(&added).unwrap();
        let untested = "reads the added tables [\"fixture_tag\"] where present, and its text tests \
                        none of them by to_regclass('TABLE')";
        assert_eq!(
            says(
                Statement::from(Pg::script("PERFORM 1 FROM fixture_tag;"))
                    .reading_where_present(&["fixture_tag"])
            ),
            untested
        );
        // Tested by another table's name, or by a word that only starts like it.
        for test in ["fixture_other", "fixture_ta"] {
            assert_eq!(
                says(
                    Statement::from(Pg::script(format!(
                        "IF to_regclass('{test}') IS NOT NULL THEN PERFORM 1 FROM fixture_tag; \
                         END IF;"
                    )))
                    .reading_where_present(&["fixture_tag"])
                ),
                untested,
                "{test}"
            );
        }
        // Read where present and never named by its text.
        assert_eq!(
            says(
                Statement::from(Pg::script("UPDATE counter SET last = 1;"))
                    .reading_where_present(&["fixture_tag"])
            ),
            "names the added tables [\"fixture_tag\"], and its text names []"
        );
        // Read and said by neither declaration.
        assert_eq!(
            says(Statement::from(Pg::script(
                "IF to_regclass('fixture_tag') IS NOT NULL THEN PERFORM 1 FROM fixture_tag; END IF;"
            ))),
            "names the added tables [], and its text names [\"fixture_tag\"]"
        );
    }

    #[test]
    fn a_table_read_where_present_its_text_writes_by_any_writing_verb_is_said() {
        let added = added();
        let tested = |write: &str| {
            Statement::from(Pg::script(format!(
                "IF to_regclass('fixture_tag') IS NOT NULL THEN {write} END IF;"
            )))
            .reading_where_present(&["fixture_tag"])
            .disagreement(&added)
        };
        let writes = |verb: &str| {
            Some(format!(
                "reads the added tables [\"fixture_tag\"] where present, and its text writes \
                 them: {verb} fixture_tag"
            ))
        };
        for (write, verb) in [
            ("INSERT INTO fixture_tag VALUES (1);", "INSERT INTO"),
            ("UPDATE fixture_tag SET v = 1;", "UPDATE"),
            ("DELETE FROM fixture_tag;", "DELETE FROM"),
            (
                "MERGE INTO fixture_tag t USING counter c ON true WHEN MATCHED THEN DELETE;",
                "MERGE INTO",
            ),
            ("TRUNCATE fixture_tag;", "TRUNCATE"),
            // In any case, quoted, after ONLY or its schema's name.
            (
                "insert into \"fixture_tag\" (id) VALUES (1);",
                "INSERT INTO",
            ),
            ("Update ONLY public.FIXTURE_TAG SET v = 1;", "UPDATE"),
            (
                "DELETE FROM ONLY \"public\".\"fixture_tag\";",
                "DELETE FROM",
            ),
            (
                "MERGE INTO only fixture_tag USING counter ON true WHEN MATCHED THEN DELETE;",
                "MERGE INTO",
            ),
            (
                "TRUNCATE TABLE ONLY fixture_tag RESTART IDENTITY;",
                "TRUNCATE",
            ),
            // Any of a truncate's list.
            ("TRUNCATE counter *, ONLY public.fixture_tag;", "TRUNCATE"),
            // Inside a statement that reads it too.
            (
                "WITH gone AS (DELETE FROM fixture_tag RETURNING id) SELECT 1 FROM fixture_tag;",
                "DELETE FROM",
            ),
        ] {
            assert_eq!(tested(write), writes(verb), "{write}");
        }
        // In its answer as in its block, and each table it writes, in the store's order.
        let answered = Statement::from(Pg::script_then(
            "IF to_regclass('fixture_tag') IS NOT NULL AND to_regclass('fixture_mark') IS NOT NULL \
             THEN UPDATE fixture_mark SET v = 1; END IF;",
            "(SELECT 1 FROM fixture_tag); TRUNCATE fixture_tag",
        ));
        assert_eq!(
            answered
                .reading_where_present(&["fixture_tag", "fixture_mark"])
                .disagreement(&added),
            Some(
                "reads the added tables [\"fixture_tag\", \"fixture_mark\"] where present, and its \
                 text writes them: TRUNCATE fixture_tag, UPDATE fixture_mark"
                    .into()
            )
        );
        // Untested is said before written.
        assert_eq!(
            Statement::from(Pg::script("UPDATE fixture_tag SET v = 1;"))
                .reading_where_present(&["fixture_tag"])
                .disagreement(&added),
            Some(
                "reads the added tables [\"fixture_tag\"] where present, and its text tests none \
                 of them by to_regclass('TABLE')"
                    .into()
            )
        );
    }

    #[test]
    fn a_table_read_where_present_its_text_only_reads_or_writes_by_another_name_agrees() {
        let added = added();
        let tested = |read: &str| {
            Statement::from(Pg::script(format!(
                "IF to_regclass('fixture_tag') IS NOT NULL THEN {read} END IF;"
            )))
            .reading_where_present(&["fixture_tag"])
            .disagreement(&added)
        };
        for read in [
            "SELECT doc INTO found FROM fixture_tag;",
            "SELECT 1 FROM fixture_tag FOR UPDATE;",
            "SELECT 1 FROM fixture_tag FOR UPDATE OF fixture_tag;",
            "UPDATE counter SET last = (SELECT count(*) FROM fixture_tag);",
            "INSERT INTO counter SELECT 1 FROM fixture_tag;",
            "DELETE FROM counter USING fixture_tag WHERE counter.id = fixture_tag.id;",
            "MERGE INTO counter USING fixture_tag ON true WHEN MATCHED THEN DELETE;",
            "TRUNCATE counter; PERFORM 1 FROM fixture_tag;",
            "INSERT INTO counter (v) VALUES ((SELECT 1 FROM fixture_tag)) ON CONFLICT (id) DO \
             UPDATE SET v = 1;",
            // A table whose name only starts like it, said in neither declaration.
            "UPDATE fixture_tagged SET v = (SELECT 1 FROM fixture_tag);",
        ] {
            assert_eq!(tested(read), None, "{read}");
        }
        // A table it names it may write beside one it reads where present.
        assert_eq!(
            Statement::from(Pg::script(
                "IF to_regclass('fixture_tag') IS NOT NULL THEN PERFORM 1 FROM fixture_tag; \
                 END IF; TRUNCATE fixture_mark; DELETE FROM fixture_mark;"
            ))
            .naming(&["fixture_mark"])
            .reading_where_present(&["fixture_tag"])
            .disagreement(&added),
            None
        );
        // A table no step of this store defines is not compared, written or not.
        assert_eq!(
            Statement::from(Pg::script("UPDATE setting SET v = 1;"))
                .reading_where_present(&["setting"])
                .disagreement(&added),
            None
        );
    }

    #[test]
    fn the_open_experiments_read_only_reads_its_table_where_present() {
        let armed = || Statement::from(Pg::script(super::super::postgres::experiments::ARMED));
        let added = [(crate::experiment::TABLE.to_owned(), 1)];
        assert_eq!(
            armed()
                .reading_where_present(&[crate::experiment::TABLE])
                .disagreement(&added),
            None
        );
    }

    #[test]
    fn the_writes_read_from_a_text_are_each_verbs_next_word() {
        assert_eq!(
            written(
                "TRUNCATE TABLE ONLY a *, s.b, ONLY \"c\" RESTART IDENTITY; update d set v = 1; \
                 insert INTO e (v) VALUES (1); DELETE FROM f; MERGE INTO g USING h ON true"
            ),
            [
                ("TRUNCATE", "a"),
                ("TRUNCATE", "b"),
                ("TRUNCATE", "c"),
                ("UPDATE", "d"),
                ("INSERT INTO", "e"),
                ("DELETE FROM", "f"),
                ("MERGE INTO", "g"),
            ]
        );
        // A verb its text ends on, or one of its words alone, writes nothing.
        let none: [(&str, &str); 0] = [];
        for text in ["", "UPDATE", "DELETE FROM", "INSERT v INTO a", "DELETE a"] {
            assert_eq!(written(text)[..], none[..], "{text}");
        }
        assert_eq!(written("TRUNCATE a,"), [("TRUNCATE", "a")]);
        // A word is its ASCII letters, digits and underscores; a double quote none; any other
        // character, a single quote among them, one of its own; a space none.
        assert_eq!(
            words("to_regclass('a_1') \"B\".c\té;"),
            [
                "to_regclass",
                "(",
                "'",
                "a_1",
                "'",
                ")",
                "B",
                ".",
                "c",
                "é",
                ";"
            ]
        );
    }

    #[test]
    fn each_way_a_statement_says_other_tables_than_its_text_names_is_said() {
        let added = added();
        let says = |statement: Statement| statement.disagreement(&added).unwrap();
        assert_eq!(
            says(Statement::from(Pg::script("UPDATE fixture_tag SET v = 1;"))),
            "names the added tables [], and its text names [\"fixture_tag\"]"
        );
        assert_eq!(
            says(
                Statement::from(Pg::script("UPDATE counter SET v = 1;")).naming(&["fixture_mark"])
            ),
            "names the added tables [\"fixture_mark\"], and its text names []"
        );
        assert_eq!(
            says(
                Statement::from(Pg::script_then(
                    "UPDATE fixture_tag SET v = 1;",
                    "(SELECT 1 FROM fixture_mark)"
                ))
                .naming(&["fixture_tag"])
            ),
            "names the added tables [\"fixture_tag\"], and its text names [\"fixture_tag\", \
             \"fixture_mark\"]"
        );
    }
}
