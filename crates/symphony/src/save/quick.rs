//! Quick chat and task saves retain their page context and task intent.

use super::{Failure, Saves, quick_task, string};
use crate::asks;
use serde_json::{Value, json};
use symphony_plugin::Actor;

struct PageContext {
    page: String,
    doc: String,
    anchor: String,
}

enum Filing {
    Saved(String),
    New(Box<symphony_board::NewTask>),
}

impl Saves {
    /// Apply a quick save asked by `actor`, its lines under their short name, with its page
    /// context and any already recorded task intent.
    pub(super) fn quick(
        &self,
        scope: &str,
        route: &str,
        payload: &Value,
        actor: &Actor,
    ) -> Result<Value, Failure> {
        let by = actor.name();
        let title = string(payload, "title").trim();
        if route == "/api/quick-task" {
            if title.chars().count() > symphony_api::QUICK_TASK_TITLE_MAX {
                return Err(format!(
                    "Use at most {} characters for the task title",
                    symphony_api::QUICK_TASK_TITLE_MAX
                )
                .into());
            }
            let identity = quick_task::identity(payload)?;
            let Some(mut receipt) =
                quick_task::Receipt::open(&self.root, &identity, scope, payload)?
            else {
                return Ok(quick_task::pending(
                    "This task is being saved; checking for confirmation…",
                ));
            };
            if let Some(result) = receipt.completed() {
                return result;
            }
            let result = self.quick_task(scope, payload, &identity, &receipt, actor);
            return receipt.finish(result);
        }
        let PageContext { page, doc, anchor } = self.quick_context(scope, payload)?;
        let mut text = string(payload, "text").trim().to_string();
        if doc.is_empty() && !page.is_empty() && !text.is_empty() {
            text.push_str(&format!("\n\n(sent from {page})"));
        }
        let store = asks::AskStore::open(&asks::default_path(
            &self.root,
            std::env::var("ASKS_DB").ok().as_deref(),
        ))?;
        let readme = crate::project::Project::of(&self.root).entrypoints[0].route("README.md");
        let id = store.ask_by(
            if doc.is_empty() { &readme } else { &doc },
            &text,
            if doc.is_empty() { "" } else { &anchor },
            "",
            by,
        )?;
        Ok(json!({"id":id}))
    }

    fn quick_task(
        &self,
        scope: &str,
        payload: &Value,
        identity: &str,
        receipt: &quick_task::Receipt,
        actor: &Actor,
    ) -> Result<Value, Failure> {
        let by = actor.name();
        let record = quick_task::load(&self.root, identity, scope, payload).map_err(|error| {
            if receipt.fresh {
                before_dispatch(error)
            } else {
                error
            }
        })?;
        if let Some(record) = record {
            return match self.store_as(&record.task().by, record.machine()) {
                Ok(store) if record.held() => {
                    quick_task::hold(&store, &record, &receipt.fingerprint)
                }
                Ok(store) => quick_task::create(
                    &store,
                    &record.task(),
                    &receipt.fingerprint,
                    quick_task::Attempt::Check,
                ),
                Err(error) => Ok(quick_task::pending(&error.error)),
            };
        }
        if !receipt.fresh {
            return match self.store_for(actor) {
                Ok(store) => match quick_task::recover(&store, by, &receipt.fingerprint) {
                    Ok(Some(saved)) => Ok(saved),
                    Ok(None) => Err(Failure { status: 422,
                        error: "This task save stopped before dispatch; your text is kept for another try".into() }),
                    Err(error) => Ok(quick_task::pending(&error.error)),
                },
                Err(error) => Ok(quick_task::pending(&error.error)),
            };
        }
        let context = self.quick_context(scope, payload)?;
        let store = self.store_for(actor).map_err(before_dispatch)?;
        // Their words are held for people where they may not direct agents: filing starts no
        // agent, and no agent reads the task until someone who may passes it on.
        let held = !(store.may_direct_agents(by)).map_err(|error| before_dispatch(error.into()))?;
        let new = match self.quick_task_fields(
            payload,
            context,
            &store,
            (&receipt.fingerprint, by),
            held,
        )? {
            Filing::Saved(slug) => return Ok(json!({"slug":slug})),
            Filing::New(new) => new,
        };
        let machine = symphony_board::workflow::is_machine(actor);
        let record = quick_task::reserve(&self.root, identity, scope, payload, &new, machine, held)
            .map_err(before_dispatch)?;
        if held {
            return quick_task::hold(&store, &record, &receipt.fingerprint);
        }
        quick_task::create(
            &store,
            &record.task(),
            &receipt.fingerprint,
            quick_task::Attempt::First,
        )
    }

    /// The task `payload` asks for, on the page `context` names, saved under `fingerprint` by
    /// `by`: its slug the one asked for, else one made from its title that no task has, where it
    /// is filed. One `held` for people keeps the slug asked for or none, as its pass makes it then
    /// ([`symphony_board::Store::pass_task`]): the slug of one made from its words would carry
    /// them. A task already saved under the fingerprint answers its slug.
    fn quick_task_fields(
        &self,
        payload: &Value,
        context: PageContext,
        store: &symphony_board::Store,
        (fingerprint, by): (&str, &str),
        held: bool,
    ) -> Result<Filing, Failure> {
        let PageContext { page, doc, anchor } = context;
        let title = string(payload, "title").trim();
        let mut slug = string(payload, "slug").trim().to_string();
        if slug.is_empty() && !held {
            let base = symphony_board::held::slug_of(title);
            slug.clone_from(&base);
            let mut n = 1;
            loop {
                match store.get(&slug) {
                    Ok(task) if crate::taskview::is_quick_task(&task, fingerprint, by) => {
                        return Ok(Filing::Saved(task.slug));
                    }
                    Ok(_) => {
                        n += 1;
                        slug = format!("{base}-{n}");
                    }
                    Err(symphony_board::Error::Refused(_)) => break,
                    Err(e) => return Err(before_dispatch(e.into())),
                }
            }
        }
        let mut body = string(payload, "body").trim().to_string();
        if !page.is_empty() {
            if !body.is_empty() {
                body.push_str("\n\n");
            }
            body.push_str(&format!("Sent from [{page}]({page})"));
        }
        let priority = if payload["priority"].is_null() {
            2
        } else {
            payload["priority"]
                .as_i64()
                .or_else(|| payload["priority"].as_str().and_then(|s| s.parse().ok()))
                .ok_or("priority must be a number".to_string())?
        };
        Ok(Filing::New(Box::new(symphony_board::NewTask {
            slug,
            title: title.into(),
            body,
            by: by.into(),
            priority,
            status: "concept".into(),
            links: if doc.is_empty() {
                vec![]
            } else {
                vec![if anchor.is_empty() {
                    doc
                } else {
                    format!("{doc}#{anchor}")
                }]
            },
            ..symphony_board::NewTask::default()
        })))
    }

    fn quick_context(&self, scope: &str, payload: &Value) -> Result<PageContext, Failure> {
        let raw: String = string(payload, "page").chars().take(500).collect();
        let raw = raw.split_once("://").map_or(raw.as_str(), |(_, tail)| {
            tail.find('/').map_or("/", |at| &tail[at..])
        });
        let (path, anchor) = raw.split_once('#').unwrap_or((raw, ""));
        let path = path.split('?').next().unwrap_or("");
        let path = decode(path).unwrap_or_else(|| path.to_string());
        let mut page = format!(
            "{path}{}",
            if anchor.is_empty() {
                String::new()
            } else {
                format!("#{anchor}")
            }
        );
        let (root, rel) = self.scope(scope, &path)?;
        if root != self.root {
            page = self.page(&root, &rel, anchor)?;
        }
        // Keep the branch page's full URL when resolving its quick-chat fallback.
        let doc = if root == self.root && Self::target(&root, &rel).is_ok() {
            rel
        } else {
            String::new()
        };
        Ok(PageContext {
            page,
            doc,
            anchor: anchor.into(),
        })
    }
}

fn before_dispatch(error: Failure) -> Failure {
    Failure {
        status: if error.status >= 500 {
            422
        } else {
            error.status
        },
        error: error.error,
    }
}

fn decode(value: &str) -> Option<String> {
    let mut bytes = value.bytes();
    let mut out = Vec::new();
    while let Some(b) = bytes.next() {
        out.push(if b == b'%' {
            u8::try_from(
                char::from(bytes.next()?).to_digit(16)? * 16
                    + char::from(bytes.next()?).to_digit(16)?,
            )
            .ok()?
        } else {
            b
        });
    }
    String::from_utf8(out).ok()
}
