//! Generic gRPC operation metadata and executor extension point.
//!
//! The core owns the `GrpcOperation` data shape and dispatch hook; the actual
//! client transport lives in an optional adapter crate implementing
//! [`GrpcExecutor`]. This keeps `mcp-factory-core` free of tonic/prost
//! dependencies while allowing generated or handwritten servers to expose
//! first-class gRPC operations.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::auth::AuthProvider;
use crate::error::ProxyError;
use crate::tools::ToolResult;

fn is_false(value: &bool) -> bool {
    !*value
}

/// One generic gRPC RPC, identified by fully-qualified service and method name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrpcOperation {
    /// Fully-qualified service name, e.g. `google.kidsmanagement.v1.KidsManagementService`.
    pub service: String,
    /// RPC method name, e.g. `ListMembers`.
    pub method: String,
    /// When true, the request/response payload is opaque protobuf bytes rather
    /// than a schema-described message (`payload_base64` argument/result).
    #[serde(default, skip_serializing_if = "is_false")]
    pub raw: bool,
}

impl GrpcOperation {
    pub fn new(service: impl Into<String>, method: impl Into<String>) -> Self {
        Self {
            service: service.into(),
            method: method.into(),
            raw: false,
        }
    }

    pub fn raw(service: impl Into<String>, method: impl Into<String>) -> Self {
        Self {
            service: service.into(),
            method: method.into(),
            raw: true,
        }
    }

    /// Full gRPC HTTP/2 path, e.g. `/pkg.Service/Method`.
    pub fn path(&self) -> String {
        format!("/{}/{}", self.service, self.method)
    }
}

/// Transport adapter for [`GrpcOperation`] tools.
///
/// The server attaches this through `McpProxyServerBuilder::grpc_executor`.
/// Implementations own channel setup, message encoding, status mapping and
/// streaming policy; the core only validates tool arguments and dispatches.
#[async_trait]
pub trait GrpcExecutor: Send + Sync {
    async fn execute_grpc(
        &self,
        operation: &GrpcOperation,
        arguments: &Value,
        auth: &dyn AuthProvider,
    ) -> Result<ToolResult, ProxyError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ExecutionKind, McpProxyServer, ProxyConfig, ToolHints, ToolSpec};
    use async_trait::async_trait;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    struct FakeGrpc {
        seen: Arc<Mutex<Vec<(String, Value)>>>,
    }

    #[async_trait]
    impl GrpcExecutor for FakeGrpc {
        async fn execute_grpc(
            &self,
            operation: &GrpcOperation,
            arguments: &Value,
            _auth: &dyn AuthProvider,
        ) -> Result<ToolResult, ProxyError> {
            self.seen
                .lock()
                .unwrap()
                .push((operation.path(), arguments.clone()));
            let value = json!({"ok": true, "method": operation.method});
            Ok(ToolResult::text(value.to_string()).with_structured(Some(value)))
        }
    }

    #[tokio::test]
    async fn grpc_execution_requires_executor_and_dispatches() {
        let spec = ToolSpec {
            name: "echo".into(),
            description: "echo".into(),
            input_schema: json!({"type":"object","properties":{"message":{"type":"string"}}}),
            execution: ExecutionKind::Grpc(GrpcOperation::new("test.EchoService", "Echo")),
            hints: ToolHints {
                read_only: Some(true),
                ..Default::default()
            },
        };
        let no_executor = McpProxyServer::builder(ProxyConfig::default())
            .tools_owned(vec![spec.clone()])
            .unwrap()
            .build()
            .unwrap();
        let error = no_executor
            .invoke_tool("echo", json!({"message":"hi"}))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("GrpcExecutor"));

        let seen = Arc::new(Mutex::new(Vec::new()));
        let server = McpProxyServer::builder(ProxyConfig::default())
            .tools_owned(vec![spec])
            .unwrap()
            .grpc_executor(Arc::new(FakeGrpc { seen: seen.clone() }))
            .build()
            .unwrap();
        let response = server
            .invoke_tool("echo", json!({"message":"hi"}))
            .await
            .unwrap();
        let value: Value = serde_json::from_str(&response).unwrap();
        assert_eq!(value["ok"], true);
        assert_eq!(value["method"], "Echo");
        let seen = seen.lock().unwrap();
        assert_eq!(seen[0].0, "/test.EchoService/Echo");
        assert_eq!(seen[0].1["message"], "hi");
    }
}
