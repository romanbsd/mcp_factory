//! MCP Factory core runtime: proxy MCP tools to REST and GraphQL backends.

pub mod auth;
pub mod completions;
pub mod config;
pub mod custom;
pub mod error;
pub mod graphql;
pub mod grpc;
pub mod operations;
pub mod prompts;
pub mod resources;
pub mod rest;
pub mod server;
pub mod tasks;
pub mod tools;
pub mod transfers;
pub mod transport;

pub use async_trait::async_trait;
pub use auth::{oauth_logout, oauth_status, run_oauth_login, AuthProvider};
pub use chrono;
pub use completions::CompletionProvider;
pub use config::{AuthConfig, ProxyConfig, TransportMode};
pub use custom::{
    confirmation_schema, ContextualToolHandler, ContextualToolSpec, CustomToolHandler,
    CustomToolSpec, ElicitationOutcome, OperationInvoker, ReadOnlyToolInvoker, ToolContext,
};
pub use error::ProxyError;
pub use graphql::{GraphQLOperation, GraphQLProxyExecutor};
pub use grpc::{GrpcExecutor, GrpcOperation};
pub use operations::OperationDescriptor;
pub use prompts::{user_message, PromptHandler, PromptMessage, PromptSpec};
pub use resources::{
    ResourceBody, ResourceNotifier, ResourcePayload, ResourceProvider, ResourceSpec,
};
pub use rest::{
    resolve_media_file, MediaUploadOperation, ParamBinding, ParamLocation, RestOperation,
    RestProxyExecutor,
};
pub use rmcp::model::{
    ArgumentInfo, CompleteRequestParams, CompleteResult, CompletionContext, ElicitationSchema,
    ElicitationSchemaBuilder, Prompt, PromptArgument, PromptReference, Reference, Resource,
    ResourceContents, ResourceTemplate, ResourceTemplateReference,
};
pub use server::McpProxyServer;
pub use tokio_util;
pub use tools::{ExecutionKind, ToolBody, ToolHints, ToolRegistry, ToolResult, ToolSpec};
pub use transfers::{
    decoded_reader, read_error_prefix, shared_transfer_budget, ErrorPrefix, TransferLimits,
};
