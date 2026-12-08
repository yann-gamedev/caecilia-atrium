//! Log lokal untuk proses desktop.

use std::{error::Error, fmt, path::PathBuf};

use serde_json::{Map, Value};
use tracing::{
    Event, Subscriber,
    field::{Field, Visit},
    level_filters::LevelFilter,
    span::Record,
};
use tracing_appender::{
    non_blocking::WorkerGuard,
    rolling::{RollingFileAppender, Rotation},
};
#[cfg(debug_assertions)]
use tracing_subscriber::fmt::writer::MakeWriterExt;
use tracing_subscriber::{
    field::RecordFields,
    filter::Targets,
    fmt::{
        FmtContext, FormatEvent, FormatFields, FormattedFields, Layer, MakeWriter,
        format::Writer,
        time::{FormatTime, SystemTime},
    },
    layer::SubscriberExt,
    registry::LookupSpan,
    util::SubscriberInitExt,
};

pub(super) fn init() -> Result<WorkerGuard, Box<dyn Error + Send + Sync>> {
    let directory =
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA tidak ada")?)
            .join("CaeciliaAtrium")
            .join("logs");
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("atrium")
        .filename_suffix("jsonl")
        .max_log_files(7)
        .build(directory)?;
    let (writer, guard) = tracing_appender::non_blocking(appender);

    let level = log_level(std::env::var("ATRIUM_LOG").ok().as_deref());
    // Dependensi luar tidak ikut tercatat ketika level log aplikasi dinaikkan.
    let filter = Targets::new()
        .with_target("atrium_", level)
        .with_target("caecilia_atrium", level);
    #[cfg(debug_assertions)]
    let writer = writer.and(std::io::stderr);
    tracing_subscriber::registry()
        .with(filter)
        .with(json_log_layer(writer))
        .try_init()?;
    Ok(guard)
}

fn json_log_layer<S, W>(writer: W) -> Layer<S, RedactingFields, RedactingJson, W>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    W: for<'a> MakeWriter<'a> + 'static,
{
    tracing_subscriber::fmt::layer()
        .fmt_fields(RedactingFields)
        .event_format(RedactingJson)
        .with_writer(writer)
        .with_ansi(false)
}

fn is_sensitive(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    matches!(
        name.as_str(),
        "token"
            | "key"
            | "secret"
            | "password"
            | "authorization"
            | "note"
            | "description"
            | "prompt"
            | "content"
            | "api_key"
            | "auth_code"
            | "authorization_code"
            | "personal_notes"
            | "health_payload"
            | "health_data"
    ) || name.ends_with("_token")
        || name.ends_with("_key")
}

#[derive(Default)]
struct JsonVisitor(Map<String, Value>);

impl JsonVisitor {
    fn insert(&mut self, field: &Field, value: impl FnOnce() -> Value) {
        let name = field.name().strip_prefix("r#").unwrap_or(field.name());
        let value = if is_sensitive(name) {
            Value::from("[REDACTED]")
        } else {
            value()
        };
        self.0.insert(name.to_owned(), value);
    }
}

impl Visit for JsonVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        self.insert(field, || Value::from(format!("{value:?}")));
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.insert(field, || Value::from(value));
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.insert(field, || Value::from(value));
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.insert(field, || Value::from(value));
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.insert(field, || Value::from(value));
    }

    fn record_f64(&mut self, field: &Field, value: f64) {
        self.insert(field, || Value::from(value));
    }
}

struct RedactingFields;

impl<'a> FormatFields<'a> for RedactingFields {
    fn format_fields<R: RecordFields>(&self, mut writer: Writer<'a>, fields: R) -> fmt::Result {
        let mut visitor = JsonVisitor::default();
        fields.record(&mut visitor);
        write!(writer, "{}", Value::Object(visitor.0))
    }

    fn add_fields(
        &self,
        current: &'a mut FormattedFields<Self>,
        fields: &Record<'_>,
    ) -> fmt::Result {
        let mut visitor =
            JsonVisitor(serde_json::from_str(&current.fields).map_err(|_| fmt::Error)?);
        fields.record(&mut visitor);
        current.fields = Value::Object(visitor.0).to_string();
        Ok(())
    }
}

struct RedactingJson;

impl<S> FormatEvent<S, RedactingFields> for RedactingJson
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, RedactingFields>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let mut timestamp = String::new();
        SystemTime.format_time(&mut Writer::new(&mut timestamp))?;
        let mut fields = JsonVisitor::default();
        event.record(&mut fields);

        let metadata = event.metadata();
        let mut entry = serde_json::json!({
            "timestamp": timestamp,
            "level": metadata.level().as_str(),
            "target": metadata.target(),
            "fields": fields.0,
        });

        if let Some(scope) = ctx.event_scope() {
            let mut spans = Vec::new();
            for span in scope.from_root() {
                let extensions = span.extensions();
                let mut fields: Map<String, Value> = match extensions
                    .get::<FormattedFields<RedactingFields>>()
                {
                    Some(fields) => serde_json::from_str(&fields.fields).map_err(|_| fmt::Error)?,
                    None => Map::new(),
                };
                fields.insert("name".to_owned(), Value::from(span.name()));
                spans.push(Value::Object(fields));
            }
            if let Some(span) = spans.last() {
                entry["span"] = span.clone();
            }
            entry["spans"] = Value::Array(spans);
        }

        writeln!(writer, "{entry}")
    }
}

fn log_level(value: Option<&str>) -> LevelFilter {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse().ok())
        .unwrap_or(LevelFilter::INFO)
}

#[cfg(test)]
mod tests {
    use std::{
        io,
        sync::{Arc, Mutex},
    };

    use super::*;

    #[derive(Clone, Default)]
    struct TestWriter(Arc<Mutex<Vec<u8>>>);

    impl io::Write for TestWriter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().expect("log buffer was poisoned").write(bytes)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn capture_log(emit: impl FnOnce()) -> Value {
        let buffer = TestWriter::default();
        let writer = buffer.clone();
        let subscriber =
            tracing_subscriber::registry().with(json_log_layer(move || writer.clone()));
        tracing::subscriber::with_default(subscriber, emit);
        let output = buffer.0.lock().expect("log buffer was poisoned");
        serde_json::from_slice(&output).expect("expected one JSON log event")
    }

    #[test]
    fn json_event_redacts_sensitive_fields_and_preserves_other_values() {
        struct SensitiveDebug;
        impl fmt::Debug for SensitiveDebug {
            fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
                panic!("sensitive field must not be formatted");
            }
        }

        let event = capture_log(|| {
            tracing::info!(
                token = "example",
                key = 42_u64,
                secret = -10_i64,
                password = true,
                authorization = "example",
                note = "example",
                description = ?SensitiveDebug,
                prompt = "example",
                content = "example",
                api_key = "example",
                ToKeN = "example",
                provider_ToKeN = "example",
                Provider_KEY = "example",
                authorization_code = "example",
                health_payload = "example",
                request_id = "req-42",
                count = 3_u64,
                active = true,
                "request complete"
            );
        });

        let fields = &event["fields"];
        for field in [
            "token",
            "key",
            "secret",
            "password",
            "authorization",
            "note",
            "description",
            "prompt",
            "content",
            "api_key",
            "ToKeN",
            "provider_ToKeN",
            "Provider_KEY",
            "authorization_code",
            "health_payload",
        ] {
            assert_eq!(fields[field], "[REDACTED]", "field {field}");
        }
        assert_eq!(fields["request_id"], "req-42");
        assert_eq!(fields["count"], 3);
        assert_eq!(fields["active"], true);
        assert_eq!(fields["message"], "request complete");
        assert_eq!(event["level"], "INFO");
        assert!(event["timestamp"].is_string());
        assert!(event["target"].is_string());
    }

    #[test]
    fn json_event_redacts_span_fields_on_creation_and_record() {
        let event = capture_log(|| {
            let root = tracing::info_span!("root", token = "example", request_id = "req-42");
            let child =
                tracing::info_span!(parent: &root, "child", password = tracing::field::Empty);
            child.record("password", "example");
            tracing::info!(parent: &child, "request complete");
        });

        assert_eq!(event["span"]["name"], "child");
        assert_eq!(event["span"]["password"], "[REDACTED]");
        assert_eq!(event["spans"][0]["token"], "[REDACTED]");
        assert_eq!(event["spans"][0]["request_id"], "req-42");
        assert_eq!(event["spans"][1]["password"], "[REDACTED]");
    }

    #[test]
    fn log_level_defaults_to_info_when_missing_or_invalid() {
        assert_eq!(log_level(None), LevelFilter::INFO);
        assert_eq!(log_level(Some("")), LevelFilter::INFO);
        assert_eq!(log_level(Some("invalid")), LevelFilter::INFO);
    }

    #[test]
    fn log_level_accepts_an_override() {
        assert_eq!(log_level(Some("DEBUG")), LevelFilter::DEBUG);
        assert_eq!(log_level(Some("off")), LevelFilter::OFF);
    }
}
