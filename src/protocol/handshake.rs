use serde::{Deserialize, Serialize};

use super::{is_zero_i32, Settings};

/// Describes the host to the plugin during the handshake.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HostInfo {
    /// Host version, for example `2.7.0`.
    pub version: String,
    /// Operating system in GOOS notation.
    pub os: String,
    /// CPU architecture in GOARCH notation.
    pub arch: String,
    /// Current UI locale.
    pub locale: String,
}

/// The payload of `plugin.initialize`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InitializeParams {
    /// The host.
    pub host: HostInfo,
    /// Current settings values.
    pub settings: Settings,
    /// Permissions the person granted, possibly a subset of the manifest's.
    pub permissions: Vec<String>,
}

/// The reply to `plugin.initialize`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InitializeResult {
    /// Protocol major version the plugin implements.
    pub api_version: i32,
    /// Capabilities the plugin implements.
    pub capabilities: Vec<String>,
    /// Transports the plugin can serve, for example `["stdio", "grpc"]`.
    /// Empty means stdio only.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub transports: Vec<String>,
    /// Loopback port of the `http` capability, reported on Windows when the
    /// plugin cannot open a named pipe. Used when `http_pipe` is empty.
    #[serde(skip_serializing_if = "is_zero_i32")]
    pub http_port: i32,
    /// Loopback port of the gRPC transport, reported on Windows when the
    /// plugin cannot open a named pipe. Used when `rpc_pipe` is empty.
    #[serde(skip_serializing_if = "is_zero_i32")]
    pub rpc_port: i32,
    /// Token the host presents on the Windows gRPC transport, named pipe or
    /// loopback port.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub rpc_token: String,
    /// Absolute path of the Unix socket the gRPC transport listens on. Empty
    /// means `<NGINX_UI_PLUGIN_DATA_DIR>/rpc.sock`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub rpc_socket: String,
    /// Named pipe of the `http` capability on Windows.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub http_pipe: String,
    /// Named pipe of the gRPC transport on Windows.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub rpc_pipe: String,
}

/// The payload of `plugin.configure`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigureParams {
    /// Latest settings values.
    pub settings: Settings,
}

/// The payload of `plugin.settings.test`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SettingsTestParams {
    /// Complete candidate values: the host has already put the stored secrets
    /// in place of the redaction placeholder. The plugin must neither apply
    /// nor keep them.
    pub settings: Settings,
}

/// The reply to `plugin.settings.test`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SettingsTestResult {
    /// Whether the candidate settings work.
    pub ok: bool,
    /// A short text for the person. It must not contain a credential, a
    /// request header or a response body.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub message: String,
}

/// The reply to methods that have nothing to return, the JSON object `{}`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmptyResult {}
