mod agent;
mod commands;
mod config;
mod db;
mod git;
mod mcp;
mod mobile_preview;
mod packages;
mod patch;
mod preview;
mod pty;
mod providers;
mod security;
mod state;
mod symbols;
mod tools;
mod transcript;
mod utils;
mod workspace;

use anyhow::Context;
use std::sync::Arc;
use state::AppState;
use tauri::Manager;

/// Initialize the SQLite database
fn init_db() -> Result<rusqlite::Connection, anyhow::Error> {
    let db_path = utils::paths::get_db_path();

    // Ensure parent directory exists
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)
            .context("Failed to create database directory")?;
    }

    let conn = rusqlite::Connection::open(&db_path)
        .context("Failed to open database")?;

    // Run schema initialization
    db::schema::init_schema(&conn)
        .context("Failed to initialize database schema")?;

    Ok(conn)
}

/// Initialize the tool registry with all available tools
fn init_tool_registry() -> tools::registry::ToolRegistry {
    // ToolRegistry::new() now registers default tools internally
    tools::registry::ToolRegistry::new()
}

pub fn run() {
    // Initialize logging
    env_logger::init();

    // Load configuration
    let _config = match config::load_config() {
        Ok(cfg) => cfg,
        Err(e) => {
            log::warn!("Failed to load config, using defaults: {}", e);
            config::AppConfig::default()
        }
    };

    // Initialize database
    let db = match init_db() {
        Ok(conn) => conn,
        Err(e) => {
            log::error!("Failed to initialize database: {}", e);
            panic!("Database initialization failed: {}", e);
        }
    };

    // Initialize tool registry
    let tool_registry = Arc::new(init_tool_registry());
    
    // Initialize runtime manager
    let runtime_manager = Arc::new(crate::agent::runtime_manager::RuntimeManager::new(tool_registry.clone()));

    // Initialize audit logger with its own database connection
    let audit_logger = security::audit_log::AuditLogger::new();
    {
        let db_path = utils::paths::get_db_path();
        if let Ok(audit_conn) = rusqlite::Connection::open(&db_path) {
            audit_logger.with_connection(audit_conn);
        }
    }
    let audit_logger = std::sync::Arc::new(audit_logger);

    // Initialize mobile preview manager
    let preview_manager = mobile_preview::runtime::PreviewManager::new();

    // Initialize preview orchestrator
    let preview_orchestrator = Arc::new(tokio::sync::RwLock::new(preview::PreviewOrchestrator::new()));

    // Initialize MCP manager and restore persisted servers
    let mcp_manager = mcp::manager::McpManager::new();
    let persisted_servers = config::load_mcp_servers();
    if !persisted_servers.is_empty() {
        // Use a temporary tokio runtime to call async add_server during startup
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("Failed to create tokio runtime for MCP server restoration");
        for server_config in persisted_servers {
            if let Err(e) = rt.block_on(mcp_manager.add_server(server_config)) {
                log::warn!("Failed to restore MCP server: {}", e);
            }
        }
    }

    // Initialize package manager
    let packages_dir = utils::paths::get_app_data_dir().join("packages");
    let package_manager = packages::PackageManager::new(packages_dir);

    log::info!("Axiom app starting up");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState {
            db: std::sync::Mutex::new(db),
            tool_registry,
            runtime_manager: std::sync::Mutex::new(Some(runtime_manager)),
            audit_logger,
            preview_manager: std::sync::Mutex::new(preview_manager),
            preview_orchestrator,
            package_manager,
            model_provider: std::sync::Mutex::new(None),
            mcp_manager,
            cancellation_registry: crate::agent::runtime::CancellationRegistry::new(),
            terminal_manager: crate::pty::session::TerminalManager::new(),
            git_manager: std::sync::Mutex::new(crate::git::GitManager::new()),
        })
        .setup(|app| {
            log::info!("Axiom app started successfully");
            log::info!(
                "Database: {:?}",
                utils::paths::get_db_path()
            );
            let state = app.state::<AppState>();
            commands::config::init_provider_from_config(&state);
            
            // Set up MCP manager event emitter
            state.mcp_manager.set_event_emitter(app.handle().clone());
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // File commands
            commands::file::read_file,
            commands::file::list_files,
            commands::file::write_file,
            commands::file::search_files,
            commands::file::generate_diff,
            commands::file::create_file,
            commands::file::delete_file,
            commands::file::rename_file,
            commands::file::copy_file_path,
            // Terminal commands
            commands::terminal::execute_command,
            commands::terminal::cancel_command,
            commands::terminal::create_terminal_session,
            commands::terminal::write_terminal_input,
            commands::terminal::resize_terminal,
            commands::terminal::close_terminal_session,
            // Session commands
            commands::session::create_session,
            commands::session::list_sessions,
            commands::session::get_session,
            commands::session::delete_session,
            // Message commands
            commands::messages::save_message,
            commands::messages::get_messages,
            // Config commands
            commands::config::get_config,
            commands::config::set_config,
            commands::config::get_available_models,
            commands::config::validate_provider_key,
            // Mobile preview commands
            commands::mobile_preview::detect_mobile_project,
            commands::mobile_preview::start_preview,
            commands::mobile_preview::stop_preview,
            commands::mobile_preview::get_preview_status,
            commands::mobile_preview::get_preview_logs,
            commands::mobile_preview::generate_preview_qr,
            commands::mobile_preview::restart_preview,
            // Agent commands
            commands::agent::send_agent_message,
            commands::agent::cancel_agent_turn,
            commands::agent::clear_agent_runtime,
            // MCP commands
            commands::mcp::add_mcp_server,
            commands::mcp::remove_mcp_server,
            commands::mcp::list_mcp_servers,
            commands::mcp::enable_mcp_server,
            commands::mcp::disable_mcp_server,
            commands::mcp::start_mcp_server,
            commands::mcp::stop_mcp_server,
            commands::mcp::list_mcp_tools,
            commands::mcp::call_mcp_tool,
            commands::mcp::call_tool_by_name,
            commands::mcp::list_catalog_tools,
            commands::mcp::get_catalog_stats,
            commands::mcp::refresh_mcp_tools,
            commands::mcp::enable_tool,
            commands::mcp::disable_tool,
            // Environment doctor commands
            commands::environment_doctor::run_environment_checks,
            commands::environment_doctor::get_onboarding_status,
            commands::environment_doctor::complete_onboarding,
            // Provider health commands
            commands::provider_health::get_provider_health,
            commands::provider_health::check_provider_health,
            // Workspace commands
            commands::workspace::init_workspace,
            commands::workspace::get_workspace_tree,
            commands::workspace::get_file_metadata,
            commands::workspace::path_exists_in_workspace,
            // Symbol commands
            commands::symbols::index_file_symbols,
            commands::symbols::search_symbols,
            commands::symbols::goto_definition,
            commands::symbols::find_references,
            commands::symbols::get_file_symbols,
            // Preview orchestration commands
            commands::preview::create_preview_session,
            commands::preview::start_preview_session,
            commands::preview::stop_preview_session,
            commands::preview::restart_preview_session,
            commands::preview::remove_preview_session,
            commands::preview::get_preview_session,
            commands::preview::list_preview_sessions,
            commands::preview::get_preview_session_logs,
            commands::preview::check_preview_health,
            commands::preview::refresh_preview_devices,
            commands::preview::get_preview_devices,
            // Package commands
            commands::packages::install_package,
            commands::packages::uninstall_package,
            commands::packages::enable_package,
            commands::packages::disable_package,
            commands::packages::get_package,
            commands::packages::list_packages,
            commands::packages::list_packages_by_type,
            commands::packages::list_enabled_packages,
            commands::packages::configure_package,
            commands::packages::create_package,
            commands::packages::get_package_stats,
            // Git commands
            commands::git::git_open,
            commands::git::git_get_info,
            commands::git::git_get_status,
            commands::git::git_get_diff,
            commands::git::git_stage,
            commands::git::git_unstage,
            commands::git::git_commit,
            commands::git::git_get_branches,
            commands::git::git_checkout_branch,
            commands::git::git_create_branch,
            commands::git::git_get_history,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Tauri application");
}
