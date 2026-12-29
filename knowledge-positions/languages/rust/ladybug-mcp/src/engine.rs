//! One call on one connection of the engine: time limit, cancellation, transaction, answer.
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use lbug::{Connection, Database, QueryResult, Value as V};
use serde_json::{json, Map, Value};
use tokio_util::sync::CancellationToken;

use crate::values;

#[derive(Clone, Copy, PartialEq)]
pub enum Tool {
    Read,
    Write,
    Maintain,
}

pub struct Statement {
    pub query: String,
    pub params: Vec<(String, V)>,
}

/// How much of an answer to send, and how long the call may run.
pub struct Limits {
    pub offset: u64,
    pub max_rows: u64,
    pub max_chars: usize,
    pub timeout: Option<Duration>,
    pub deadline: Option<Instant>,
}

/// What a statement says about itself once comments and quoted text are out of the way.
struct Shape {
    first_word: String,
    joined: bool,
    setting: bool,
    /// Changes something outside the database's own data, which no rollback takes back.
    outside: bool,
}

fn shape(query: &str) -> Shape {
    let mut bare = String::new();
    let mut chars = query.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('\'' | '"' | '`', _) => {
                while let Some(inner) = chars.next() {
                    if inner == '\\' && c != '`' {
                        chars.next();
                    } else if inner == c {
                        break;
                    }
                }
                bare.push('_');
            }
            ('/', Some('/')) => while chars.next().is_some_and(|c| c != '\n') {},
            ('/', Some('*')) => {
                chars.next();
                let mut last = ' ';
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
                bare.push(' ');
            }
            _ => bare.push(c),
        }
    }
    let bare = bare.trim().trim_end_matches(|c: char| c == ';' || c.is_whitespace()).to_uppercase();
    let word = |s: &str| s.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect::<String>();
    // EXPLAIN and PROFILE only wrap a statement, and PROFILE runs it: what matters is what follows.
    let mut statement = bare.as_str();
    while matches!(word(statement).as_str(), "EXPLAIN" | "PROFILE" | "LOGICAL") {
        statement = statement[word(statement).len()..].trim_start();
    }
    let first_word = word(statement);
    let rest = statement[first_word.len()..].trim_start();
    let setting = first_word == "CALL" && rest[word(rest).len()..].trim_start().starts_with('=');
    let outside = setting
        || matches!(first_word.as_str(), "EXPORT" | "IMPORT" | "INSTALL" | "UNINSTALL" | "UPDATE" | "FORCE" | "ATTACH" | "DETACH" | "USE" | "CHECKPOINT")
        || (first_word == "COPY" && rest.starts_with('('))
        || (first_word == "LOAD" && word(rest) == "EXTENSION");
    Shape { joined: bare.contains(';'), setting, outside, first_word }
}

/// Runs the call's statements: one alone commits itself, several are one transaction.
pub fn run(db: &Database, tool: Tool, statements: Vec<Statement>, limits: &Limits, cancel: &CancellationToken) -> Result<Value, String> {
    let connection = Connection::new(db).map_err(|e| e.to_string())?;
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        // The engine's interrupt, from outside the running query. It is repeated because one sent
        // before the engine has started a statement is forgotten.
        let watcher = scope.spawn(|| {
            while !done.load(Ordering::Acquire) {
                if cancel.is_cancelled() {
                    let _ = connection.interrupt();
                }
                std::thread::park_timeout(Duration::from_millis(20));
            }
        });
        let outcome = if statements.len() == 1 {
            let only = &statements[0];
            one(&connection, tool, only, limits, cancel).map_err(|e| {
                // A statement the engine runs as several of its own may stop half way.
                match shape(&only.query).first_word.as_str() {
                    _ if tool != Tool::Write => e,
                    "CALL" | "IMPORT" => format!("{e}\nIt may have been partly applied: check before trying again."),
                    _ => format!("{e}\nNothing was changed."),
                }
            })
        } else {
            transaction(&connection, tool, &statements, limits, cancel)
        };
        done.store(true, Ordering::Release);
        watcher.thread().unpark();
        outcome.map(|result| answer(result, tool, statements.len(), limits))
    })
}

fn transaction<'db>(
    connection: &Connection<'db>,
    tool: Tool,
    statements: &[Statement],
    limits: &Limits,
    cancel: &CancellationToken,
) -> Result<QueryResult<'db>, String> {
    if let Some(n) = statements.iter().position(|s| shape(&s.query).outside) {
        return Err(format!("statement {} cannot be undone by a rollback: run it alone, or with maintain\nNothing was changed.", n + 1));
    }
    connection.query("BEGIN TRANSACTION").map_err(|e| format!("{e}\nNothing was changed."))?;
    let mut last = None;
    for (n, statement) in statements.iter().enumerate() {
        match one(connection, tool, statement, limits, cancel) {
            Ok(result) => last = Some(result),
            Err(e) => {
                // After most failures the engine has already rolled back and says so here.
                let _ = connection.query("ROLLBACK");
                return Err(format!("statement {} of {}: {e}\nNothing was changed: the transaction was rolled back.", n + 1, statements.len()));
            }
        }
    }
    if cancel.is_cancelled() {
        let _ = connection.query("ROLLBACK");
        return Err("cancelled\nNothing was changed: the transaction was rolled back.".into());
    }
    // The last statement's time limit must not cut the commit short.
    connection.set_query_timeout(0);
    connection.query("COMMIT").map_err(|e| format!("COMMIT failed: {e}\nWhether anything was changed is not known: read before trying again."))?;
    last.ok_or_else(|| "no statements".into())
}

fn one<'db>(connection: &Connection<'db>, tool: Tool, statement: &Statement, limits: &Limits, cancel: &CancellationToken) -> Result<QueryResult<'db>, String> {
    let shape = shape(&statement.query);
    if shape.joined {
        // The engine would answer for the first one only and hide what the others did or failed at.
        return Err("one statement per query (write takes `statements` for several)".into());
    }
    if matches!(shape.first_word.as_str(), "BEGIN" | "COMMIT" | "ROLLBACK") {
        return Err("transactions are the server's: give write several `statements`".into());
    }
    if cancel.is_cancelled() {
        return Err("cancelled".into());
    }
    let left = match limits.deadline {
        Some(deadline) => deadline.saturating_duration_since(Instant::now()).as_millis() as u64,
        None => 0, // the engine's "no limit"
    };
    if limits.deadline.is_some() && left == 0 {
        return Err(over_time(limits));
    }
    connection.set_query_timeout(left);
    let params: Vec<(&str, V)> = statement.params.iter().map(|(n, v)| (n.as_str(), v.clone())).collect();
    let result = if tool == Tool::Read {
        connection.prepare(&statement.query).and_then(|mut prepared| {
            // The engine counts these as reading, though they write files or change settings.
            if !prepared.is_read_only() || shape.setting || matches!(shape.first_word.as_str(), "COPY" | "EXPORT" | "ANALYZE" | "USE") {
                return Err(lbug::Error::FailedQuery("refused: not a read-only statement; use write or maintain".into()));
            }
            connection.execute(&mut prepared, params)
        })
    } else if params.is_empty() {
        // Not prepared: the engine turns index creation into several statements, which prepare refuses.
        connection.query(&statement.query)
    } else {
        connection.prepare(&statement.query).and_then(|mut prepared| connection.execute(&mut prepared, params))
    };
    result.map_err(|e| {
        let text = e.to_string();
        if text.contains("Interrupted") && cancel.is_cancelled() {
            "cancelled".into()
        } else if text.contains("Interrupted") && limits.deadline.is_some_and(|d| Instant::now() >= d) {
            over_time(limits)
        } else {
            text
        }
    })
}

pub fn over_time(limits: &Limits) -> String {
    format!("time limit of {} ms reached; raise timeout_ms (0: none)", limits.timeout.unwrap_or_default().as_millis())
}

/// The rows from `offset` that fit the limits, cut only between rows and never without saying so.
fn answer(mut result: QueryResult, tool: Tool, statements: usize, limits: &Limits) -> Value {
    let mut names: Vec<String> = Vec::new();
    for name in result.get_column_names() {
        // Two columns of one name would be one key: the later one is numbered.
        let mut unique = name.clone();
        let mut n = 1;
        while names.contains(&unique) {
            n += 1;
            unique = format!("{name}_{n}");
        }
        names.push(unique);
    }
    let columns: Vec<Value> =
        names.iter().zip(result.get_column_data_types()).map(|(name, kind)| json!({"name": name, "type": values::type_name(&kind)})).collect();
    let (total, compile_ms, execution_ms) = (result.get_num_tuples(), result.get_compiling_time(), result.get_execution_time());
    let mut rows = Vec::new();
    let mut chars = 0;
    let mut failed = None;
    for row in result.by_ref().skip(limits.offset as usize) {
        if rows.len() as u64 >= limits.max_rows {
            break;
        }
        let row = match row {
            Ok(row) => row,
            Err(e) => {
                failed = Some(e.to_string());
                break;
            }
        };
        let row = Value::Object(names.iter().cloned().zip(row.iter().map(values::to_json)).collect::<Map<_, _>>());
        chars += row.to_string().len();
        // The first row always goes, however long: otherwise paging would never move.
        if chars > limits.max_chars && !rows.is_empty() {
            break;
        }
        rows.push(row);
    }
    let next = limits.offset + rows.len() as u64;
    let truncated = next < total;
    let mut answer = json!({"columns": columns, "returned": rows.len(), "row_count": total, "offset": limits.offset, "truncated": truncated,
                            "rows": rows, "statements_run": statements, "compile_ms": compile_ms, "execution_ms": execution_ms});
    if let Some(error) = failed {
        // Said in the answer and not as a failed call: whatever the statements changed stays changed.
        answer["note"] = json!(format!("the statement ran, but row {next} could not be read: {error}"));
    } else if truncated && tool == Tool::Write {
        answer["note"] = json!("rows left out by max_rows / max_chars. Do not run the write again for them: fetch them with read.");
    } else if truncated {
        answer["next_offset"] = json!(next);
        answer["note"] = json!("more rows: call again with offset = next_offset (the statement runs again, so ORDER BY), or raise max_rows / max_chars.");
    }
    answer
}
