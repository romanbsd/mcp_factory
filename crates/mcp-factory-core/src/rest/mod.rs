use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use tokio_util::io::ReaderStream;

use crate::auth::AuthProvider;
use crate::error::ProxyError;
use crate::tools::{ExecutionKind::Rest as ExecutionKindRest, ToolBody, ToolResult, ToolSpec};

/// Refuse to buffer an upstream response whose declared length exceeds this, so
/// a huge (or hostile) response can't exhaust memory. Chunked responses with no
/// Content-Length bypass the check — an acceptable best-effort guard.
pub(crate) const MAX_RESPONSE_BYTES: u64 = 64 * 1024 * 1024;

/// Path-segment encoding set: blocks `/` (and every other reserved/unsafe byte)
/// so a value can't inject a new path segment, but keeps the RFC 3986 unreserved
/// characters `- . _ ~` so dates/UUIDs/etc. aren't needlessly percent-mangled.
const PATH_VALUE: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParamLocation {
    Path,
    Query,
    /// A query binding whose upstream name differs from its MCP argument name.
    QueryAlias(String),
    Header,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamBinding {
    pub name: String,
    pub location: ParamLocation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestOperation {
    pub method: String,
    pub path_template: String,
    pub params: Vec<ParamBinding>,
    pub body_fields: Vec<String>,
    #[serde(default)]
    pub content_type: Option<String>,
    /// When true, the single `body` argument is serialized verbatim as the
    /// request body (array/scalar/free-form bodies).
    #[serde(default)]
    pub raw_body: bool,
    #[serde(default)]
    pub media: Option<MediaUploadOperation>,
}

impl RestOperation {
    fn legacy_query_key<'a>(
        &self,
        binding: &'a ParamBinding,
        args: &Map<String, Value>,
        properties: Option<&Value>,
    ) -> Result<Option<&'a str>, ProxyError> {
        let ParamLocation::QueryAlias(wire_name) = &binding.location else {
            return Ok(None);
        };
        if wire_name == &binding.name || !args.contains_key(wire_name) {
            return Ok(None);
        }
        // A wire name may already belong to a different public argument.
        if properties.is_some_and(|properties| properties.get(wire_name).is_some())
            || self.body_fields.contains(wire_name)
            || self.params.iter().any(|other| &other.name == wire_name)
        {
            return Ok(None);
        }
        if args.contains_key(&binding.name) {
            return Err(ProxyError::Validation(format!(
                "conflicting arguments `{}` and `{}`; provide one spelling",
                binding.name, wire_name
            )));
        }
        Ok(Some(wire_name))
    }

    pub(crate) fn normalize_query_aliases(
        &self,
        args: &mut Value,
        input_schema: &Value,
    ) -> Result<(), ProxyError> {
        let Some(args) = args.as_object_mut() else {
            return Ok(());
        };
        let properties = input_schema.get("properties");
        for binding in &self.params {
            if let Some(value) = self
                .legacy_query_key(binding, args, properties)?
                .and_then(|wire_name| args.remove(wire_name))
            {
                args.insert(binding.name.clone(), value);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaUploadOperation {
    pub path_template: String,
    #[serde(default)]
    pub accepted_content_types: Vec<String>,
    #[serde(default)]
    pub max_size: Option<u64>,
}

#[derive(Clone)]
pub struct RestProxyExecutor {
    client: reqwest::Client,
    base_url: String,
    auth: Arc<dyn AuthProvider>,
    media_root: Option<PathBuf>,
    compact_jsonapi: bool,
}

impl RestProxyExecutor {
    pub(crate) fn with_auth(&self, auth: Arc<dyn AuthProvider>) -> Self {
        let mut executor = self.clone();
        executor.auth = auth;
        executor
    }

    pub fn new(
        client: reqwest::Client,
        base_url: String,
        auth: Arc<dyn AuthProvider>,
        media_root: Option<PathBuf>,
    ) -> Self {
        Self {
            client,
            base_url,
            auth,
            media_root,
            compact_jsonapi: false,
        }
    }

    /// Strip JSON:API link/relationship boilerplate from JSON responses and
    /// minify them (see [`compact_jsonapi`]).
    pub fn with_compact_jsonapi(mut self, enabled: bool) -> Self {
        self.compact_jsonapi = enabled;
        self
    }

    /// Open an upstream stream using the same routing/authentication as raw execution.
    pub async fn open_response(
        &self,
        tool: &ToolSpec,
        args: &Value,
    ) -> Result<reqwest::Response, ProxyError> {
        let ExecutionKindRest(operation) = &tool.execution else {
            return Err(ProxyError::Other("expected REST execution".to_string()));
        };
        let path_template = operation
            .media
            .as_ref()
            .map_or(operation.path_template.as_str(), |media| {
                media.path_template.as_str()
            });
        let mut url = request_url(
            &self.base_url,
            path_template,
            operation,
            args,
            self.auth.as_ref(),
            tool.input_schema.get("properties"),
        )?;
        if operation.media.is_some() {
            url.query_pairs_mut().append_pair("uploadType", "media");
        }
        let mut request = self
            .client
            .request(parse_method(&operation.method)?, url)
            // Prefer JSON so we can attach structuredContent, but still accept
            // anything (e.g. binary downloads).
            .header(reqwest::header::ACCEPT, "application/json, */*");

        request = self.auth.apply_request_auth(request).await?;
        request = apply_headers(request, operation, args)?;

        let content_type = operation
            .content_type
            .as_deref()
            .unwrap_or("application/json");
        if let Some(media) = &operation.media {
            request = attach_media_body(request, media, args, self.media_root.as_deref()).await?;
        } else if operation.raw_body {
            if let Some(body) = args.as_object().and_then(|obj| obj.get("body")) {
                request = apply_body(request, content_type, body);
            } else {
                request = apply_empty_body(request, &operation.method);
            }
        } else if let Some(body) = build_body(operation, args)? {
            request = apply_body(request, content_type, &body);
        } else {
            request = apply_empty_body(request, &operation.method);
        }

        Ok(request.send().await?)
    }

    pub async fn execute(&self, tool: &ToolSpec, args: Value) -> Result<ToolResult, ProxyError> {
        let response = self.open_response(tool, &args).await?;
        let status = response.status();
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        // Surface navigation/quota headers the model can't otherwise see.
        let meta = collect_header_hints(response.headers());
        // Raw binary/report responses share the workflow transfer budget.
        // JSON control-plane requests stay outside it: uploads hold a permit
        // while reserving/committing/reconciling through those operations.
        let transfer_permit = if !is_texty(&content_type) {
            Some(
                crate::shared_transfer_budget()
                    .acquire_owned()
                    .await
                    .map_err(|_| ProxyError::Other("transfer service is closed".into()))?,
            )
        } else {
            None
        };
        if let Some(len) = response.content_length() {
            if len > MAX_RESPONSE_BYTES {
                return Err(ProxyError::Other(format!(
                    "upstream response too large: {len} bytes"
                )));
            }
        }

        if !status.is_success() {
            let body = read_limited_text(response).await.unwrap_or_default();
            return Ok(error_result(status, &content_type, body, meta));
        }

        // 204 / empty success: some gRPC-transcoded APIs (e.g. Android
        // Publisher's App Recovery endpoint) use 204 for an all-default JSON
        // response rather than "{}". Callers that treat the body as JSON
        // (mcp-factory-core's own high-level clients included) would otherwise
        // try to parse the human-readable "204 No Content" status line, which
        // fails with a confusing "trailing characters" JSON error. Report it as
        // an empty object, same as an empty-bodied 200.
        if status == reqwest::StatusCode::NO_CONTENT {
            return Ok(ToolResult {
                structured: Some(Value::Object(Map::new())),
                meta,
                ..ToolResult::text("{}".to_string())
            });
        }

        // Text passes through as a string (`.text()` honors the declared
        // charset); non-text is handed back as raw bytes so the server can wrap
        // it in a proper binary/image MCP content block instead of mangling it.
        let body = if is_texty(&content_type) {
            let mut text = read_limited_text(response).await?;
            // JSON objects also ride along as `structuredContent` so clients can
            // read fields directly. MCP requires structuredContent to be an
            // object, so arrays/scalars stay text-only.
            let is_json = content_type.to_ascii_lowercase().contains("json");
            // Some gRPC-transcoded APIs (e.g. Android Publisher's release/recovery
            // endpoints) send a zero-byte 200 body for an all-default response
            // instead of "{}" — treat that as an empty object rather than a JSON
            // parse failure.
            if is_json && text.trim().is_empty() {
                ToolResult {
                    structured: Some(Value::Object(Map::new())),
                    meta,
                    ..ToolResult::text("{}".to_string())
                }
            } else {
                let mut structured = if is_json {
                    serde_json::from_str::<Value>(&text)
                        .ok()
                        .filter(Value::is_object)
                } else {
                    None
                };
                if let Some(value) = structured.as_mut().filter(|_| self.compact_jsonapi) {
                    compact_jsonapi(value);
                    text = value.to_string();
                }
                ToolResult {
                    structured,
                    meta,
                    ..ToolResult::text(text)
                }
            }
        } else {
            let data = read_limited_bytes(response).await?;
            // Decompression is CPU-bound (up to MAX_RESPONSE_BYTES): keep it off
            // the async workers.
            let gzip_type = content_type.clone();
            let (data, decoded) = tokio::task::spawn_blocking(move || {
                // Retain the permit even if the waiting async call is canceled.
                let _permit = transfer_permit;
                let decoded = gunzip_text(&gzip_type, &data);
                (data, decoded)
            })
            .await
            .map_err(|error| ProxyError::Other(format!("gzip decoding failed: {error}")))?;
            match decoded? {
                Some(text) => {
                    let mut meta = meta;
                    meta.insert("decoded".to_string(), Value::from("gzip"));
                    meta.insert("http.content-type".to_string(), Value::from(content_type));
                    ToolResult {
                        meta,
                        ..ToolResult::text(text)
                    }
                }
                None => ToolResult {
                    body: ToolBody::Binary {
                        data,
                        mime: content_type,
                    },
                    structured: None,
                    meta,
                    is_error: false,
                },
            }
        };
        Ok(body)
    }
}

/// Drop JSON:API noise an LLM can't act on: per-resource `links`, and
/// relationships left empty once their links are gone (no `data` because
/// they were not `include`d, and no `meta`). Only objects shaped like
/// JSON:API resources (string `type`) are touched; top-level `links`/`meta`
/// (pagination) are kept.
pub(crate) fn compact_jsonapi(document: &mut Value) {
    let Some(document) = document.as_object_mut() else {
        return;
    };
    for key in ["data", "included"] {
        match document.get_mut(key) {
            Some(Value::Array(resources)) => resources.iter_mut().for_each(compact_resource),
            Some(resource) => compact_resource(resource),
            None => {}
        }
    }
}

fn compact_resource(resource: &mut Value) {
    let Some(resource) = resource
        .as_object_mut()
        .filter(|resource| resource.get("type").is_some_and(Value::is_string))
    else {
        return;
    };
    resource.remove("links");
    let Some(Value::Object(relationships)) = resource.get_mut("relationships") else {
        return;
    };
    relationships.retain(|_, relationship| match relationship.as_object_mut() {
        Some(relationship) => {
            relationship.remove("links");
            !relationship.is_empty()
        }
        None => true,
    });
    if relationships.is_empty() {
        resource.remove("relationships");
    }
}

pub(crate) async fn read_limited_text(response: reqwest::Response) -> Result<String, ProxyError> {
    read_limited_text_with_limit(response, MAX_RESPONSE_BYTES).await
}

pub(crate) async fn read_limited_text_with_limit(
    response: reqwest::Response,
    max_bytes: u64,
) -> Result<String, ProxyError> {
    let bytes = read_limited_response(response, max_bytes).await?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub(crate) async fn read_limited_bytes(response: reqwest::Response) -> Result<Vec<u8>, ProxyError> {
    read_limited_response(response, MAX_RESPONSE_BYTES).await
}

async fn read_limited_response(
    mut response: reqwest::Response,
    max_bytes: u64,
) -> Result<Vec<u8>, ProxyError> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        let new_len = body.len() + chunk.len();
        if new_len as u64 > max_bytes {
            return Err(ProxyError::Other(format!(
                "upstream response too large: more than {max_bytes} bytes"
            )));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// Whitelisted response headers that carry clues a client/LLM can act on:
/// where a created resource lives, pagination, rate-limit budget, caching.
const HINT_HEADERS: &[&str] = &[
    "location",
    "link",
    "retry-after",
    "etag",
    "x-ratelimit-remaining",
    "x-ratelimit-limit",
    "x-ratelimit-reset",
    "content-range",
    "x-request-id",
    "x-rate-limit",
];

fn collect_header_hints(headers: &reqwest::header::HeaderMap) -> Map<String, Value> {
    let mut meta = Map::new();
    for name in HINT_HEADERS {
        if let Some(value) = headers.get(*name).and_then(|v| v.to_str().ok()) {
            meta.insert(format!("http.{name}"), Value::String(value.to_string()));
        }
    }
    meta
}

/// Build a tool-level error result from a non-2xx response, with machine-usable
/// hints: whether it's worth retrying, any `Retry-After`, an auth cue, and the
/// parsed body: `problem` for `application/problem+json` (RFC 7807), `body`
/// for any other JSON (e.g. JSON:API `errors[]` with code/detail/source).
fn error_result(
    status: reqwest::StatusCode,
    content_type: &str,
    body: String,
    meta: Map<String, Value>,
) -> ToolResult {
    let retryable = status.is_server_error() || status == reqwest::StatusCode::TOO_MANY_REQUESTS;
    let mut structured = Map::new();
    structured.insert("status".to_string(), Value::from(status.as_u16()));
    structured.insert("retryable".to_string(), Value::Bool(retryable));
    let hint = match status {
        reqwest::StatusCode::UNAUTHORIZED => {
            Some("authentication failed: credentials are missing, invalid or expired; re-authenticate")
        }
        reqwest::StatusCode::FORBIDDEN => Some(
            "authorization failed: credentials are valid but lack permission for this resource or action",
        ),
        _ => None,
    };
    if let Some(hint) = hint {
        structured.insert("hint".to_string(), Value::String(hint.to_string()));
    }
    if let Some(retry_after) = meta.get("http.retry-after") {
        structured.insert("retry_after".to_string(), retry_after.clone());
    }
    // Parse JSON bodies so codes, details and source pointers stay
    // machine-readable; the raw text is kept in the content block either way.
    let content_type = content_type.to_ascii_lowercase();
    if content_type.contains("json") {
        if let Ok(parsed) = serde_json::from_str::<Value>(&body) {
            let key = if content_type.contains("problem+json") {
                "problem"
            } else {
                "body"
            };
            structured.insert(key.to_string(), parsed);
        }
    }
    ToolResult {
        body: ToolBody::Text(format!("upstream returned {status}: {body}")),
        structured: Some(Value::Object(structured)),
        meta,
        is_error: true,
    }
}

/// Attach a request body using the declared content type. Form bodies are
/// urlencoded; everything else is sent as JSON.
///
/// ponytail: only `application/x-www-form-urlencoded` is special-cased; nested
/// objects in a form body aren't flattened. Add multipart / deep-form support
/// if a real schema needs it.
fn apply_body(
    request: reqwest::RequestBuilder,
    content_type: &str,
    body: &Value,
) -> reqwest::RequestBuilder {
    if content_type == "application/x-www-form-urlencoded" {
        request.form(body)
    } else {
        request
            .header(reqwest::header::CONTENT_TYPE, content_type)
            .json(body)
    }
}

/// `reqwest` sends no `Content-Length` header at all for a request built
/// without a `.body(...)` call. Some gRPC-transcoded action endpoints (e.g.
/// Android Publisher's `edits:validate`/`edits:commit`) reject a bodyless
/// POST with `411 Length Required` unless `Content-Length: 0` is explicit.
fn apply_empty_body(request: reqwest::RequestBuilder, method: &str) -> reqwest::RequestBuilder {
    if matches!(
        method.to_ascii_uppercase().as_str(),
        "POST" | "PUT" | "PATCH"
    ) {
        request.header(reqwest::header::CONTENT_LENGTH, "0")
    } else {
        request
    }
}

/// True for content types safe to hand back as a UTF-8 string. Anything else
/// (images, PDFs, octet-stream, ...) would be corrupted by lossy UTF-8 decoding,
/// so it is base64-encoded instead.
/// Gzip-typed bodies (e.g. App Store Connect sales/finance reports served as
/// `application/a-gzip`) that decompress to UTF-8 are returned as text; any
/// other payload, including corrupt gzip, stays binary. Only expansion past
/// the response cap is an error.
fn gunzip_text(content_type: &str, data: &[u8]) -> Result<Option<String>, ProxyError> {
    use std::io::Read;

    let ct = content_type.to_ascii_lowercase();
    let gzip_typed = [
        "application/gzip",
        "application/x-gzip",
        "application/a-gzip",
    ]
    .iter()
    .any(|kind| ct.starts_with(kind));
    if !gzip_typed || !data.starts_with(&[0x1f, 0x8b]) {
        return Ok(None);
    }
    let mut decoded = Vec::new();
    if flate2::read::MultiGzDecoder::new(data)
        .take(MAX_RESPONSE_BYTES + 1)
        .read_to_end(&mut decoded)
        .is_err()
    {
        return Ok(None);
    }
    if decoded.len() as u64 > MAX_RESPONSE_BYTES {
        return Err(ProxyError::Other(format!(
            "decompressed response too large: more than {MAX_RESPONSE_BYTES} bytes"
        )));
    }
    Ok(String::from_utf8(decoded).ok())
}

fn is_texty(content_type: &str) -> bool {
    let ct = content_type.to_ascii_lowercase();
    ct.is_empty()
        || ct.starts_with("text/")
        || ct.contains("json")
        || ct.contains("xml")
        || ct.contains("javascript")
        || ct.contains("csv")
        || ct.contains("urlencoded")
}

pub fn substitute_path(template: &str, args: &Value) -> Result<String, ProxyError> {
    let mut path = template.to_string();
    if let Some(obj) = args.as_object() {
        for (key, value) in obj {
            path = substitute_path_binding(&path, key, value)?;
        }
    }
    if path.contains('{') {
        return Err(ProxyError::Validation(
            "missing required path parameters".to_string(),
        ));
    }
    Ok(path)
}

fn substitute_path_binding(path: &str, key: &str, value: &Value) -> Result<String, ProxyError> {
    let placeholder = format!("{{{key}}}");
    let reserved_placeholder = format!("{{+{key}}}");
    let mut resolved = path.to_string();
    if resolved.contains(&reserved_placeholder) {
        // RFC 6570 reserved expansion supports
        // resource names such as `apps/123`. Preserve separators while
        // encoding each segment and neutralizing traversal segments.
        let replacement = encode_reserved_path_value(value)?;
        resolved = resolved.replace(&reserved_placeholder, &replacement);
    }
    if resolved.contains(&placeholder) {
        // Percent-encode per segment so a value like "../admin" or "a/b"
        // can't inject extra path segments (traversal / wrong endpoint).
        let replacement = encode_path_value(value)?;
        resolved = resolved.replace(&placeholder, &replacement);
    }
    Ok(resolved)
}

fn reject_dot_segment(segment: &str) -> Result<(), ProxyError> {
    // The WHATWG URL parser normalizes both "." / ".." and their percent-encoded
    // forms (%2E) during Url::parse and Url::set_path, which would silently undo
    // any segment-level encoding and redirect the request to another path. Reject
    // such segments outright instead of trying to neutralize them.
    if segment == "." || segment == ".." {
        return Err(ProxyError::Validation(format!(
            "path parameter value contains dot segment {segment:?}"
        )));
    }
    Ok(())
}

fn encode_reserved_path_value(value: &Value) -> Result<String, ProxyError> {
    let raw = value_to_string(value)?;
    let segments = raw.split('/').collect::<Vec<_>>();
    for segment in &segments {
        reject_dot_segment(segment)?;
    }
    let encoded = segments
        .iter()
        .map(|segment| Ok(utf8_percent_encode(segment, PATH_VALUE).to_string()))
        .collect::<Result<Vec<_>, ProxyError>>()?
        .join("/");
    Ok(encoded)
}

pub fn build_url(
    base_url: &str,
    operation: &RestOperation,
    args: &Value,
    auth: &dyn AuthProvider,
) -> Result<String, ProxyError> {
    request_url(
        base_url,
        &operation.path_template,
        operation,
        args,
        auth,
        None,
    )
    .map(|url| url.to_string())
}

fn request_url(
    base_url: &str,
    path_template: &str,
    operation: &RestOperation,
    args: &Value,
    auth: &dyn AuthProvider,
    properties: Option<&Value>,
) -> Result<reqwest::Url, ProxyError> {
    let path = substitute_path(path_template, args)?;
    let mut url = resolve_operation_url(base_url, &path)?;
    if let Some((param, secret)) = auth.api_key_query() {
        append_query_pair(&mut url, &param, &secret);
    }
    append_bound_query_parameters(&mut url, operation, args, properties)?;
    canonicalize_empty_query(&mut url);
    Ok(url)
}

fn resolve_operation_url(base_url: &str, path: &str) -> Result<reqwest::Url, ProxyError> {
    if is_absolute_operation_url(path) {
        // An absolute operation URL supports schemas that span multiple upstream
        // services in a composed API surface. The
        // value is fixed at generation time; tool arguments can only replace
        // percent-encoded path segments, so callers cannot select another host.
        reqwest::Url::parse(path)
            .map_err(|e| ProxyError::Config(format!("invalid operation URL: {e}")))
    } else {
        let mut url = reqwest::Url::parse(base_url)
            .map_err(|e| ProxyError::Config(format!("invalid base_url: {e}")))?;
        url.set_path(&join_paths(url.path(), path));
        Ok(url)
    }
}

fn is_absolute_operation_url(path: &str) -> bool {
    path.starts_with("https://") || path.starts_with("http://")
}

fn append_bound_query_parameters(
    url: &mut reqwest::Url,
    operation: &RestOperation,
    args: &Value,
    properties: Option<&Value>,
) -> Result<(), ProxyError> {
    let Some(obj) = args.as_object() else {
        return Ok(());
    };
    for binding in &operation.params {
        let wire_name = match &binding.location {
            ParamLocation::Query => &binding.name,
            ParamLocation::QueryAlias(wire_name) => wire_name,
            _ => continue,
        };
        let argument_name = operation
            .legacy_query_key(binding, obj, properties)?
            .unwrap_or(&binding.name);
        let Some(value) = obj.get(argument_name) else {
            continue;
        };
        match value {
            Value::Array(items)
                if properties.is_some_and(|properties| {
                    properties[&binding.name]["x-mcp-query-explode"] == false
                }) =>
            {
                let joined = items
                    .iter()
                    .map(value_to_string)
                    .collect::<Result<Vec<_>, _>>()?
                    .join(",");
                append_query_pair(url, wire_name, &joined);
            }
            // The OpenAPI form/explode default uses repeated pairs.
            Value::Array(items) => {
                for item in items {
                    append_query_pair(url, wire_name, &value_to_string(item)?);
                }
            }
            _ => {
                append_query_pair(url, wire_name, &value_to_string(value)?);
            }
        }
    }
    Ok(())
}

fn append_query_pair(url: &mut reqwest::Url, name: &str, value: &str) {
    url.query_pairs_mut().append_pair(name, value);
}

fn canonicalize_empty_query(url: &mut reqwest::Url) {
    // `query_pairs_mut` materializes an empty `?` even when there are no
    // query arguments. Keep no-query URLs canonical.
    if url.query() == Some("") {
        url.set_query(None);
    }
}

fn join_paths(base: &str, path: &str) -> String {
    let base = base.trim_end_matches('/');
    let path = path.trim_start_matches('/');
    if base.is_empty() {
        format!("/{path}")
    } else {
        format!("{base}/{path}")
    }
}

fn apply_headers(
    mut request: reqwest::RequestBuilder,
    operation: &RestOperation,
    args: &Value,
) -> Result<reqwest::RequestBuilder, ProxyError> {
    let Some(obj) = args.as_object() else {
        return Ok(request);
    };
    for binding in &operation.params {
        if binding.location == ParamLocation::Header {
            if let Some(value) = obj.get(&binding.name) {
                request = request.header(&binding.name, value_to_string(value)?);
            }
        }
    }
    Ok(request)
}

/// Resolve `relative` (a caller-supplied path) to a regular file inside the
/// configured media root. Rejects absolute paths, `..`/`.` components and
/// symlinks that escape the root; error messages never echo the path.
pub async fn resolve_media_file(
    configured_root: Option<&Path>,
    relative: &str,
) -> Result<(PathBuf, std::fs::Metadata), ProxyError> {
    let root = configured_root.ok_or_else(|| {
        ProxyError::Config("media upload is disabled; configure MCP_FACTORY_MEDIA_ROOT".to_string())
    })?;
    let relative = PathBuf::from(relative);
    if relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(ProxyError::Validation(
            "mediaFile must be a relative path without traversal".to_string(),
        ));
    }

    let canonical_root = tokio::fs::canonicalize(root)
        .await
        .map_err(|_| ProxyError::Config("configured media root is unavailable".to_string()))?;
    let canonical_file = tokio::fs::canonicalize(canonical_root.join(relative))
        .await
        .map_err(|_| ProxyError::Validation("media file is unavailable".to_string()))?;
    if !canonical_file.starts_with(&canonical_root) {
        return Err(ProxyError::Validation(
            "media file resolves outside the configured root".to_string(),
        ));
    }
    let metadata = tokio::fs::metadata(&canonical_file)
        .await
        .map_err(|_| ProxyError::Validation("media file is unavailable".to_string()))?;
    if !metadata.is_file() {
        return Err(ProxyError::Validation(
            "media path does not identify a regular file".to_string(),
        ));
    }
    Ok((canonical_file, metadata))
}

async fn attach_media_body(
    request: reqwest::RequestBuilder,
    media: &MediaUploadOperation,
    args: &Value,
    configured_root: Option<&Path>,
) -> Result<reqwest::RequestBuilder, ProxyError> {
    let root = configured_root.ok_or_else(|| {
        ProxyError::Config("media upload is disabled; configure MCP_FACTORY_MEDIA_ROOT".to_string())
    })?;
    let object = args
        .as_object()
        .ok_or_else(|| ProxyError::Validation("media arguments must be an object".to_string()))?;
    let relative = object
        .get("mediaFile")
        .and_then(Value::as_str)
        .ok_or_else(|| ProxyError::Validation("mediaFile is required".to_string()))?;
    let (canonical_file, metadata) = resolve_media_file(Some(root), relative).await?;
    if let Some(max_size) = media.max_size {
        if metadata.len() > max_size {
            return Err(ProxyError::Validation(format!(
                "media file exceeds provider limit of {max_size} bytes"
            )));
        }
    }

    let content_type = object
        .get("mediaContentType")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| {
            media
                .accepted_content_types
                .iter()
                .find(|value| !value.ends_with("/*"))
                .cloned()
        })
        .unwrap_or_else(|| "application/octet-stream".to_string());
    if !media.accepted_content_types.is_empty()
        && !media
            .accepted_content_types
            .iter()
            .any(|accepted| media_type_matches(accepted, &content_type))
    {
        return Err(ProxyError::Validation(format!(
            "mediaContentType {content_type:?} is not accepted by the provider"
        )));
    }
    let header_value = reqwest::header::HeaderValue::from_str(&content_type)
        .map_err(|_| ProxyError::Validation("mediaContentType is invalid".to_string()))?;
    let file = tokio::fs::File::open(canonical_file)
        .await
        .map_err(|_| ProxyError::Validation("media file is unavailable".to_string()))?;
    Ok(request
        .header(reqwest::header::CONTENT_TYPE, header_value)
        .header(reqwest::header::CONTENT_LENGTH, metadata.len())
        .body(reqwest::Body::wrap_stream(ReaderStream::new(file))))
}

fn media_type_matches(accepted: &str, actual: &str) -> bool {
    accepted == actual
        || accepted
            .strip_suffix("/*")
            .is_some_and(|prefix| actual.starts_with(&format!("{prefix}/")))
}

fn build_body(operation: &RestOperation, args: &Value) -> Result<Option<Value>, ProxyError> {
    if operation.body_fields.is_empty() {
        return Ok(None);
    }
    let Some(obj) = args.as_object() else {
        return Ok(None);
    };
    let mut body = Map::new();
    for field in &operation.body_fields {
        if let Some(value) = obj.get(field) {
            body.insert(field.clone(), value.clone());
        }
    }
    if body.is_empty() {
        Ok(None)
    } else {
        Ok(Some(Value::Object(body)))
    }
}

fn parse_method(method: &str) -> Result<reqwest::Method, ProxyError> {
    reqwest::Method::from_bytes(method.as_bytes())
        .map_err(|_| ProxyError::Config(format!("invalid HTTP method: {method}")))
}

fn value_to_string(value: &Value) -> Result<String, ProxyError> {
    match value {
        Value::String(s) => Ok(s.clone()),
        Value::Number(n) => Ok(n.to_string()),
        Value::Bool(b) => Ok(b.to_string()),
        other => Err(ProxyError::Validation(format!(
            "cannot convert value to string: {other}"
        ))),
    }
}

/// Encode a path-parameter value into a single URL segment. Arrays use the
/// OpenAPI `simple` style (comma-joined), each element individually encoded.
fn encode_path_value(value: &Value) -> Result<String, ProxyError> {
    match value {
        Value::Array(items) => {
            if items.is_empty() {
                return Err(ProxyError::Validation(
                    "empty array for path parameter".to_string(),
                ));
            }
            let encoded = items
                .iter()
                .map(
                    |item| Ok(utf8_percent_encode(&value_to_string(item)?, PATH_VALUE).to_string()),
                )
                .collect::<Result<Vec<_>, ProxyError>>()?;
            Ok(encoded.join(","))
        }
        _ => {
            let raw = value_to_string(value)?;
            reject_dot_segment(&raw)?;
            Ok(utf8_percent_encode(&raw, PATH_VALUE).to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::auth_provider_from_config;
    use crate::config::AuthConfig;
    use serde_json::json;

    #[test]
    fn compact_jsonapi_strips_links_and_empty_relationships() {
        let mut document = json!({
            "data": [{
                "type": "apps",
                "id": "1",
                "attributes": {"name": "App", "links": "an attribute, kept"},
                "relationships": {
                    "builds": {"links": {"self": "s", "related": "r"}},
                    "appInfos": {"links": {"self": "s"}, "data": [{"type": "appInfos", "id": "9"}]},
                    "betaGroups": {"meta": {"paging": {"total": 2}}}
                },
                "links": {"self": "https://api.example.com/v1/apps/1"}
            }],
            "included": [{
                "type": "appInfos",
                "id": "9",
                "relationships": {"app": {"links": {"related": "r"}}},
                "links": {"self": "s"}
            }],
            "links": {"self": "s", "next": "https://api.example.com/v1/apps?cursor=x"},
            "meta": {"paging": {"total": 1, "limit": 1}}
        });

        compact_jsonapi(&mut document);

        assert_eq!(
            document,
            json!({
                "data": [{
                    "type": "apps",
                    "id": "1",
                    "attributes": {"name": "App", "links": "an attribute, kept"},
                    "relationships": {
                        "appInfos": {"data": [{"type": "appInfos", "id": "9"}]},
                        "betaGroups": {"meta": {"paging": {"total": 2}}}
                    }
                }],
                "included": [{"type": "appInfos", "id": "9"}],
                "links": {"self": "s", "next": "https://api.example.com/v1/apps?cursor=x"},
                "meta": {"paging": {"total": 1, "limit": 1}}
            })
        );
    }

    #[test]
    fn compact_jsonapi_handles_single_resource_and_null_data() {
        let mut single = json!({
            "data": {
                "type": "builds",
                "id": "b",
                "relationships": {"app": {"data": null, "links": {"related": "r"}}},
                "links": {"self": "s"}
            }
        });
        compact_jsonapi(&mut single);
        // A null to-one is information ("no build attached"), so it stays.
        assert_eq!(
            single,
            json!({"data": {"type": "builds", "id": "b", "relationships": {"app": {"data": null}}}})
        );

        let mut not_jsonapi = json!({"data": null, "errors": [{"links": {"about": "x"}}]});
        compact_jsonapi(&mut not_jsonapi);
        assert_eq!(
            not_jsonapi,
            json!({"data": null, "errors": [{"links": {"about": "x"}}]})
        );

        // Plain REST payloads that merely use a `data` key are not resources.
        let plain = json!({
            "data": [{"name": "x", "links": ["a"], "relationships": {"r": {}}}],
            "included": {"links": {"self": "s"}}
        });
        let mut compacted = plain.clone();
        compact_jsonapi(&mut compacted);
        assert_eq!(compacted, plain);
    }

    #[test]
    fn substitutes_path_params() {
        let path = substitute_path("/pets/{id}", &json!({"id": "42"})).unwrap();
        assert_eq!(path, "/pets/42");
    }

    #[test]
    fn percent_encodes_path_params() {
        // A slash in a path value must not create a new segment (no traversal);
        // unreserved chars like '.' and '-' are kept intact.
        let path = substitute_path("/pets/{id}", &json!({"id": "1/../admin"})).unwrap();
        assert_eq!(path, "/pets/1%2F..%2Fadmin");
        let dated = substitute_path("/logs/{day}", &json!({"day": "2020-01-01"})).unwrap();
        assert_eq!(dated, "/logs/2020-01-01");
    }

    #[test]
    fn array_path_param_uses_simple_style() {
        let path = substitute_path("/pets/{ids}", &json!({"ids": [1, 2, "a/b"]})).unwrap();
        assert_eq!(path, "/pets/1,2,a%2Fb");
    }

    #[test]
    fn reserved_path_expansion_rejects_dot_segments() {
        let err = substitute_path(
            "/v1/{+name}:fetch",
            &json!({"name": "apps/org.example/../release"}),
        )
        .unwrap_err();
        assert!(err.to_string().contains("dot segment"));
    }

    #[test]
    fn plain_path_value_rejects_dot_segments() {
        let err = substitute_path("/pets/{id}", &json!({"id": ".."})).unwrap_err();
        assert!(err.to_string().contains("dot segment"));
    }

    #[test]
    fn url_supports_legacy_and_same_name_query_aliases() {
        let mut operation = RestOperation {
            method: "GET".into(),
            path_template: "/report".into(),
            params: vec![ParamBinding {
                name: "filters".into(),
                location: ParamLocation::QueryAlias("filters[]".into()),
            }],
            body_fields: vec![],
            content_type: None,
            raw_body: false,
            media: None,
        };
        let auth =
            auth_provider_from_config(&AuthConfig::None, reqwest::Client::new(), false).unwrap();
        let build = |operation: &RestOperation, arguments| {
            build_url("https://example.test", operation, &arguments, auth.as_ref())
        };
        assert_eq!(
            build(&operation, json!({"filters[]": ["a", "b"]})).unwrap(),
            "https://example.test/report?filters%5B%5D=a&filters%5B%5D=b"
        );
        assert!(build(&operation, json!({"filters": ["a"], "filters[]": ["b"]})).is_err());
        operation.params[0].location = ParamLocation::QueryAlias("filters".into());
        let mut arguments = json!({"filters": ["a"]});
        operation
            .normalize_query_aliases(&mut arguments, &json!({"type": "object"}))
            .unwrap();
        assert_eq!(
            build(&operation, arguments).unwrap(),
            "https://example.test/report?filters=a"
        );
    }

    #[test]
    fn absolute_operation_url_rejects_dot_segments() {
        let operation = RestOperation {
            method: "GET".to_string(),
            path_template: "https://reports.example.com/v1/{+name}".to_string(),
            params: vec![ParamBinding {
                name: "name".to_string(),
                location: ParamLocation::Path,
            }],
            body_fields: vec![],
            content_type: None,
            raw_body: false,
            media: None,
        };
        let auth =
            auth_provider_from_config(&AuthConfig::None, reqwest::Client::new(), false).unwrap();
        let err = build_url(
            "https://publisher.example.com",
            &operation,
            &json!({"name": "../admin"}),
            auth.as_ref(),
        )
        .unwrap_err();
        assert!(err.to_string().contains("dot segment"));
    }

    #[test]
    fn array_query_param_expands_to_repeated_pairs() {
        let operation = RestOperation {
            method: "GET".to_string(),
            path_template: "/pets".to_string(),
            params: vec![ParamBinding {
                name: "tag".to_string(),
                location: ParamLocation::Query,
            }],
            body_fields: vec![],
            content_type: None,
            raw_body: false,
            media: None,
        };
        let auth =
            auth_provider_from_config(&AuthConfig::None, reqwest::Client::new(), false).unwrap();
        let url = build_url(
            "https://api.example.com/v1",
            &operation,
            &json!({"tag": ["dog", "cat"]}),
            auth.as_ref(),
        )
        .unwrap();
        assert_eq!(url, "https://api.example.com/v1/pets?tag=dog&tag=cat");
    }

    #[test]
    fn absolute_operation_url_overrides_base_url() {
        let operation = RestOperation {
            method: "GET".to_string(),
            path_template: "https://reports.example.com/v1/apps/{app}".to_string(),
            params: vec![ParamBinding {
                name: "app".to_string(),
                location: ParamLocation::Path,
            }],
            body_fields: vec![],
            content_type: None,
            raw_body: false,
            media: None,
        };
        let auth =
            auth_provider_from_config(&AuthConfig::None, reqwest::Client::new(), false).unwrap();
        let url = build_url(
            "https://publisher.example.com",
            &operation,
            &json!({"app": "org.example.app"}),
            auth.as_ref(),
        )
        .unwrap();
        assert_eq!(url, "https://reports.example.com/v1/apps/org.example.app");
    }

    fn gzip(bytes: &[u8]) -> Vec<u8> {
        use std::io::Write;
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(bytes).unwrap();
        encoder.finish().unwrap()
    }

    #[test]
    fn gunzip_text_decodes_gzip_typed_utf8_only() {
        let report = "Provider\tSKU\tUnits\nVENDOR\tcom.example\t3\n";
        assert_eq!(
            gunzip_text("application/a-gzip", &gzip(report.as_bytes())).unwrap(),
            Some(report.to_string())
        );
        // Binary content inside gzip stays binary.
        assert_eq!(
            gunzip_text("application/gzip", &gzip(&[0xff, 0xfe, 0x00])).unwrap(),
            None
        );
        // Only gzip-typed responses are touched.
        assert_eq!(
            gunzip_text("application/octet-stream", &gzip(b"x")).unwrap(),
            None
        );
        // A gzip type without the gzip magic is left as-is.
        assert_eq!(gunzip_text("application/a-gzip", b"plain").unwrap(), None);
        // Corrupt gzip falls back to the raw bytes instead of failing.
        assert_eq!(
            gunzip_text("application/a-gzip", &[0x1f, 0x8b, 0x00]).unwrap(),
            None
        );
    }

    #[test]
    fn is_texty_classifies_content_types() {
        assert!(is_texty("application/json"));
        assert!(is_texty("text/html; charset=utf-8"));
        assert!(is_texty("")); // missing header defaults to text
        assert!(!is_texty("image/png"));
        assert!(!is_texty("application/octet-stream"));
    }

    #[tokio::test]
    async fn limited_stream_rejects_chunked_overflow() {
        let mock_server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_string("1234567890x"))
            .mount(&mock_server)
            .await;
        let response = reqwest::Client::new()
            .get(mock_server.uri())
            .send()
            .await
            .unwrap();
        let err = read_limited_response(response, 10).await.unwrap_err();
        assert!(err.to_string().contains("upstream response too large"));
    }

    #[test]
    fn empty_array_path_param_errors() {
        assert!(substitute_path("/pets/{ids}", &json!({"ids": []})).is_err());
    }

    #[test]
    fn error_result_classifies_status() {
        let meta = Map::new();
        let server = error_result(
            reqwest::StatusCode::INTERNAL_SERVER_ERROR,
            "text/plain",
            "boom".to_string(),
            meta.clone(),
        );
        assert!(server.is_error);
        let s = server.structured.unwrap();
        assert_eq!(s["status"], 500);
        assert_eq!(s["retryable"], true);

        let unauth = error_result(
            reqwest::StatusCode::UNAUTHORIZED,
            "text/plain",
            "nope".to_string(),
            meta,
        );
        let s = unauth.structured.unwrap();
        assert_eq!(s["retryable"], false);
        assert!(s["hint"]
            .as_str()
            .unwrap()
            .starts_with("authentication failed"));

        let forbidden = error_result(
            reqwest::StatusCode::FORBIDDEN,
            "text/plain",
            "no".to_string(),
            Map::new(),
        );
        let hint = forbidden.structured.unwrap()["hint"].clone();
        assert!(hint.as_str().unwrap().starts_with("authorization failed"));
    }

    #[test]
    fn error_result_parses_json_api_errors() {
        let body = r#"{"errors":[{"id":"8d5b-req","status":"409","code":"ENTITY_ERROR.ATTRIBUTE.INVALID","title":"An attribute value is invalid.","detail":"versionString already used","source":{"pointer":"/data/attributes/versionString"}}]}"#;
        let result = error_result(
            reqwest::StatusCode::CONFLICT,
            "application/json; charset=utf-8",
            body.to_string(),
            Map::new(),
        );
        assert!(result
            .body
            .clone()
            .into_text()
            .contains("versionString already used"));
        let s = result.structured.unwrap();
        assert_eq!(s["status"], 409);
        let error = &s["body"]["errors"][0];
        assert_eq!(error["code"], "ENTITY_ERROR.ATTRIBUTE.INVALID");
        assert_eq!(error["id"], "8d5b-req");
        assert_eq!(error["source"]["pointer"], "/data/attributes/versionString");
        assert!(s.get("problem").is_none());
    }

    #[test]
    fn error_result_parses_problem_json() {
        let s = error_result(
            reqwest::StatusCode::BAD_REQUEST,
            "application/problem+json",
            r#"{"title":"bad","detail":"x"}"#.to_string(),
            Map::new(),
        )
        .structured
        .unwrap();
        assert_eq!(s["problem"]["title"], "bad");
    }

    #[test]
    fn collect_header_hints_whitelists() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("location", "/pets/1".parse().unwrap());
        headers.insert("x-custom", "ignored".parse().unwrap());
        let meta = collect_header_hints(&headers);
        assert_eq!(meta["http.location"], "/pets/1");
        assert!(!meta.contains_key("http.x-custom"));
    }

    #[test]
    fn builds_query_string() {
        let operation = RestOperation {
            method: "GET".to_string(),
            path_template: "/pets".to_string(),
            params: vec![ParamBinding {
                name: "limit".to_string(),
                location: ParamLocation::Query,
            }],
            body_fields: vec![],
            content_type: None,
            raw_body: false,
            media: None,
        };
        let auth =
            auth_provider_from_config(&AuthConfig::None, reqwest::Client::new(), false).unwrap();
        let url = build_url(
            "https://api.example.com/v1",
            &operation,
            &json!({"limit": 10}),
            auth.as_ref(),
        )
        .unwrap();
        assert_eq!(url, "https://api.example.com/v1/pets?limit=10");
    }

    #[test]
    fn builds_json_body_from_fields() {
        let operation = RestOperation {
            method: "POST".to_string(),
            path_template: "/pets".to_string(),
            params: vec![],
            body_fields: vec!["name".to_string(), "tag".to_string()],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        };
        let body = build_body(
            &operation,
            &json!({"name": "fluffy", "tag": "dog", "ignored": true}),
        )
        .unwrap();
        assert_eq!(body, Some(json!({"name": "fluffy", "tag": "dog"})));
    }

    #[test]
    fn skips_body_when_no_fields_are_present() {
        let operation = RestOperation {
            method: "POST".to_string(),
            path_template: "/pets".to_string(),
            params: vec![],
            body_fields: vec!["name".to_string()],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        };
        assert_eq!(build_body(&operation, &json!({})).unwrap(), None);
    }
}
