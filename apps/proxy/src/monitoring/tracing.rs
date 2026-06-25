use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Distributed tracing with OpenTelemetry-style spans
#[derive(Debug, Clone)]
pub struct SpanContext {
    pub trace_id: String,
    pub span_id: String,
    pub parent_span_id: Option<String>,
}

/// A span representing a unit of work
#[derive(Debug, Clone)]
pub struct Span {
    pub name: String,
    pub context: SpanContext,
    pub start_time: Instant,
    pub end_time: Option<Instant>,
    pub attributes: HashMap<String, String>,
    pub events: Vec<SpanEvent>,
    pub status: SpanStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SpanStatus {
    Ok,
    Error(String),
}

#[derive(Debug, Clone)]
pub struct SpanEvent {
    pub name: String,
    pub timestamp: Instant,
    pub attributes: HashMap<String, String>,
}

/// Distributed tracing manager
pub struct TracingManager {
    active_spans: Arc<Mutex<HashMap<String, Span>>>,
    completed_spans: Arc<Mutex<Vec<Span>>>,
}

impl TracingManager {
    /// Create a new tracing manager
    pub fn new() -> Self {
        Self {
            active_spans: Arc::new(Mutex::new(HashMap::new())),
            completed_spans: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Generate a unique trace ID
    pub fn generate_trace_id() -> String {
        uuid::Uuid::new_v4().to_string()
    }

    /// Generate a unique span ID
    pub fn generate_span_id() -> String {
        uuid::Uuid::new_v4().to_string()[..8].to_string()
    }

    /// Start a new span
    pub fn start_span(&self, name: &str, parent_context: Option<SpanContext>) -> SpanContext {
        let trace_id = parent_context
            .as_ref()
            .map(|ctx| ctx.trace_id.clone())
            .unwrap_or_else(|| Self::generate_trace_id());
        
        let span_id = Self::generate_span_id();
        
        let span = Span {
            name: name.to_string(),
            context: SpanContext {
                trace_id: trace_id.clone(),
                span_id: span_id.clone(),
                parent_span_id: parent_context.map(|ctx| ctx.span_id),
            },
            start_time: Instant::now(),
            end_time: None,
            attributes: HashMap::new(),
            events: Vec::new(),
            status: SpanStatus::Ok,
        };

        let span_key = format!("{}:{}", trace_id, span_id);
        let mut active_spans = self.active_spans.lock().unwrap();
        active_spans.insert(span_key, span);

        SpanContext {
            trace_id,
            span_id,
            parent_span_id: None,
        }
    }

    /// Add an attribute to an active span
    pub fn add_attribute(&self, context: &SpanContext, key: &str, value: &str) {
        let span_key = format!("{}:{}", context.trace_id, context.span_id);
        let mut active_spans = self.active_spans.lock().unwrap();
        
        if let Some(span) = active_spans.get_mut(&span_key) {
            span.attributes.insert(key.to_string(), value.to_string());
        }
    }

    /// Add an event to an active span
    pub fn add_event(&self, context: &SpanContext, name: &str, attributes: HashMap<String, String>) {
        let span_key = format!("{}:{}", context.trace_id, context.span_id);
        let mut active_spans = self.active_spans.lock().unwrap();
        
        if let Some(span) = active_spans.get_mut(&span_key) {
            span.events.push(SpanEvent {
                name: name.to_string(),
                timestamp: Instant::now(),
                attributes,
            });
        }
    }

    /// Set span status
    pub fn set_status(&self, context: &SpanContext, status: SpanStatus) {
        let span_key = format!("{}:{}", context.trace_id, context.span_id);
        let mut active_spans = self.active_spans.lock().unwrap();
        
        if let Some(span) = active_spans.get_mut(&span_key) {
            span.status = status;
        }
    }

    /// Finish a span
    pub fn finish_span(&self, context: &SpanContext) {
        let span_key = format!("{}:{}", context.trace_id, context.span_id);
        let mut active_spans = self.active_spans.lock().unwrap();
        
        if let Some(mut span) = active_spans.remove(&span_key) {
            span.end_time = Some(Instant::now());
            
            let mut completed_spans = self.completed_spans.lock().unwrap();
            completed_spans.push(span);
        }
    }

    /// Get all completed spans for a trace
    pub fn get_trace_spans(&self, trace_id: &str) -> Vec<Span> {
        let completed_spans = self.completed_spans.lock().unwrap();
        completed_spans
            .iter()
            .filter(|span| span.context.trace_id == trace_id)
            .cloned()
            .collect()
    }

    /// Get span duration in milliseconds
    pub fn get_span_duration_ms(span: &Span) -> Option<u64> {
        span.end_time.map(|end| end.duration_since(span.start_time).as_millis() as u64)
    }

    /// Export spans in OpenTelemetry JSON format
    pub fn export_spans(&self) -> String {
        let completed_spans = self.completed_spans.lock().unwrap();
        
        let spans_json: Vec<serde_json::Value> = completed_spans
            .iter()
            .map(|span| {
                serde_json::json!({
                    "traceId": span.context.trace_id,
                    "spanId": span.context.span_id,
                    "parentSpanId": span.context.parent_span_id,
                    "name": span.name,
                    "startTimeUnixNano": span.start_time.elapsed().as_nanos(),
                    "endTimeUnixNano": span.end_time.map(|t| t.elapsed().as_nanos()).unwrap_or(0),
                    "attributes": span.attributes,
                    "events": span.events.iter().map(|event| {
                        serde_json::json!({
                            "name": event.name,
                            "timestamp": event.timestamp.elapsed().as_nanos(),
                            "attributes": event.attributes
                        })
                    }).collect::<Vec<_>>(),
                    "status": match &span.status {
                        SpanStatus::Ok => "OK".to_string(),
                        SpanStatus::Error(msg) => format!("ERROR: {}", msg),
                    }
                })
            })
            .collect();

        serde_json::to_string_pretty(&spans_json).unwrap_or_default()
    }

    /// Clear completed spans
    pub fn clear_completed(&self) {
        let mut completed_spans = self.completed_spans.lock().unwrap();
        completed_spans.clear();
    }
}

impl Default for TracingManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Scoped span that automatically finishes when dropped
pub struct ScopedSpan {
    context: SpanContext,
    manager: Arc<TracingManager>,
}

impl ScopedSpan {
    /// Create a new scoped span
    pub fn new(name: &str, manager: Arc<TracingManager>, parent_context: Option<SpanContext>) -> Self {
        let context = manager.start_span(name, parent_context);
        Self {
            context,
            manager,
        }
    }

    /// Get the span context
    pub fn context(&self) -> &SpanContext {
        &self.context
    }

    /// Add an attribute
    pub fn add_attribute(&self, key: &str, value: &str) {
        self.manager.add_attribute(&self.context, key, value);
    }

    /// Add an event
    pub fn add_event(&self, name: &str, attributes: HashMap<String, String>) {
        self.manager.add_event(&self.context, name, attributes);
    }

    /// Set status
    pub fn set_status(&self, status: SpanStatus) {
        self.manager.set_status(&self.context, status);
    }
}

impl Drop for ScopedSpan {
    fn drop(&mut self) {
        self.manager.finish_span(&self.context);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tracing_manager() {
        let manager = TracingManager::new();
        let context = manager.start_span("test_operation", None);
        
        manager.add_attribute(&context, "test_key", "test_value");
        manager.finish_span(&context);
        
        let spans = manager.get_trace_spans(&context.trace_id);
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].name, "test_operation");
    }

    #[test]
    fn test_parent_span() {
        let manager = TracingManager::new();
        let parent_context = manager.start_span("parent", None);
        let child_context = manager.start_span("child", Some(parent_context.clone()));
        
        manager.finish_span(&child_context);
        manager.finish_span(&parent_context);
        
        let spans = manager.get_trace_spans(&parent_context.trace_id);
        assert_eq!(spans.len(), 2);
    }

    #[test]
    fn test_span_events() {
        let manager = TracingManager::new();
        let context = manager.start_span("test_operation", None);
        
        let mut attributes = HashMap::new();
        attributes.insert("event_key".to_string(), "event_value".to_string());
        manager.add_event(&context, "test_event", attributes);
        
        manager.finish_span(&context);
        
        let spans = manager.get_trace_spans(&context.trace_id);
        assert_eq!(spans[0].events.len(), 1);
    }

    #[test]
    fn test_span_status() {
        let manager = TracingManager::new();
        let context = manager.start_span("test_operation", None);
        
        manager.set_status(&context, SpanStatus::Error("Test error".to_string()));
        manager.finish_span(&context);
        
        let spans = manager.get_trace_spans(&context.trace_id);
        assert!(matches!(spans[0].status, SpanStatus::Error(_)));
    }

    #[test]
    fn test_scoped_span() {
        let manager = Arc::new(TracingManager::new());
        
        {
            let _span = ScopedSpan::new("test_operation", manager.clone(), None);
            _span.add_attribute("test_key", "test_value");
        }
        
        let _spans = manager.get_trace_spans(&TracingManager::generate_trace_id());
        // Span should be finished automatically
    }

    #[test]
    fn test_export_spans() {
        let manager = TracingManager::new();
        let context = manager.start_span("test_operation", None);
        manager.finish_span(&context);
        
        let export = manager.export_spans();
        assert!(export.contains("test_operation"));
    }
}
