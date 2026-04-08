use anyhow::{Context, Result};
use serde_json::Value;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::mpsc;
use tokio::sync::oneshot;
use uuid::Uuid;

use crate::mcp::protocol::{
    CallToolRequest, CallToolResponse, InitializeRequest, InitializeResponse, JsonRpcRequest,
    JsonRpcResponse, ListToolsRequest, ListToolsResponse,
};

/// Stdio-based MCP transport
pub struct StdioTransport {
    /// Child process
    child: Option<Child>,
    /// Stdin writer
    stdin: Option<ChildStdin>,
    /// Stdout reader channel
    response_tx: mpsc::Sender<JsonRpcResponse>,
    /// Response handlers
    pending_requests: std::collections::HashMap<String, oneshot::Sender<JsonRpcResponse>>,
}

impl StdioTransport {
    /// Create a new stdio transport
    pub fn new() -> (Self, mpsc::Receiver<JsonRpcResponse>) {
        let (response_tx, response_rx) = mpsc::channel(100);
        (
            Self {
                child: None,
                stdin: None,
                response_tx,
                pending_requests: std::collections::HashMap::new(),
            },
            response_rx,
        )
    }

    /// Start the transport with the given command
    pub async fn start(&mut self, command: &str, args: &[String], env: &std::collections::HashMap<String, String>) -> Result<()> {
        let mut cmd = Command::new(command);
        cmd.args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());

        for (k, v) in env {
            cmd.env(k, v);
        }

        let mut child = cmd.spawn()
            .context("Failed to spawn MCP server process")?;

        let stdin = child.stdin.take()
            .context("Failed to get stdin from child process")?;
        let stdout = child.stdout.take()
            .context("Failed to get stdout from child process")?;

        self.child = Some(child);
        self.stdin = Some(stdin);

        let response_tx = self.response_tx.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout).lines();
            while let Some(line) = reader.next_line().await.transpose() {
                match line {
                    Ok(line) if !line.trim().is_empty() => {
                        if let Ok(response) = serde_json::from_str::<JsonRpcResponse>(&line) {
                            let _ = response_tx.send(response).await;
                        }
                    }
                    Err(e) => {
                        log::error!("Error reading from MCP server stdout: {}", e);
                        break;
                    }
                    _ => {}
                }
            }
        });

        Ok(())
    }

    /// Send a request and wait for response
    pub async fn request(&mut self, method: String, params: Option<Value>) -> Result<JsonRpcResponse> {
        let id = Uuid::new_v4().to_string();
        let request = JsonRpcRequest::new(
            serde_json::json!(id),
            method,
            params,
        );

        let (tx, rx) = oneshot::channel();
        self.pending_requests.insert(id.clone(), tx);

        let request_json = serde_json::to_string(&request)
            .context("Failed to serialize JSON-RPC request")?;
        
        if let Some(stdin) = &mut self.stdin {
            stdin.write_all(request_json.as_bytes()).await?;
            stdin.write_all(b"\n").await?;
            stdin.flush().await?;
        }

        tokio::select! {
            result = rx => {
                result.context("Request channel closed")
            }
            _ = tokio::time::sleep(tokio::time::Duration::from_secs(30)) => {
                self.pending_requests.remove(&id);
                Err(anyhow::anyhow!("Request timed out"))
            }
        }
    }

    /// Handle an incoming response
    pub async fn handle_response(&mut self, response: JsonRpcResponse) {
        if let Some(id) = response.id.as_str() {
            if let Some(tx) = self.pending_requests.remove(id) {
                let _ = tx.send(response);
            }
        }
    }

    /// Stop the transport
    pub async fn stop(&mut self) -> Result<()> {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill().await;
            let _ = child.wait().await;
        }
        self.stdin = None;
        Ok(())
    }
}

/// High-level MCP client wrapper
pub struct McpClient {
    transport: StdioTransport,
}

impl McpClient {
    /// Create a new MCP client
    pub fn new() -> (Self, mpsc::Receiver<JsonRpcResponse>) {
        let (transport, response_rx) = StdioTransport::new();
        (
            Self {
                transport,
            },
            response_rx,
        )
    }

    /// Connect to an MCP server
    pub async fn connect(&mut self, command: &str, args: &[String], env: &std::collections::HashMap<String, String>) -> Result<InitializeResponse> {
        self.transport.start(command, args, env).await?;

        let init_request = InitializeRequest {
            protocol_version: "2024-11-05".to_string(),
            capabilities: Default::default(),
            client_info: crate::mcp::protocol::ClientInfo {
                name: "Axiom".to_string(),
                version: "0.1.0".to_string(),
            },
        };

        let response = self.transport
            .request("initialize".to_string(), Some(serde_json::to_value(init_request)?))
            .await?;

        let result = response.result
            .ok_or_else(|| anyhow::anyhow!("No result in initialize response"))?;
        
        let init_response: InitializeResponse = serde_json::from_value(result)?;

        self.transport
            .request("notifications/initialized".to_string(), None)
            .await?;

        Ok(init_response)
    }

    /// List available tools
    pub async fn list_tools(&mut self) -> Result<ListToolsResponse> {
        let request = ListToolsRequest::default();
        let response = self.transport
            .request("tools/list".to_string(), Some(serde_json::to_value(request)?))
            .await?;
        
        let result = response.result
            .ok_or_else(|| anyhow::anyhow!("No result in tools/list response"))?;
        
        serde_json::from_value(result).context("Failed to parse tools/list response")
    }

    /// Call a tool
    pub async fn call_tool(&mut self, name: String, arguments: Value) -> Result<CallToolResponse> {
        let request = CallToolRequest { name, arguments };
        let response = self.transport
            .request("tools/call".to_string(), Some(serde_json::to_value(request)?))
            .await?;
        
        let result = response.result
            .ok_or_else(|| anyhow::anyhow!("No result in tools/call response"))?;
        
        serde_json::from_value(result).context("Failed to parse tools/call response")
    }

    /// Disconnect from the server
    pub async fn disconnect(&mut self) -> Result<()> {
        self.transport.stop().await
    }
}

impl Clone for StdioTransport {
    fn clone(&self) -> Self {
        Self {
            child: None,
            stdin: None,
            response_tx: self.response_tx.clone(),
            pending_requests: std::collections::HashMap::new(),
        }
    }
}
