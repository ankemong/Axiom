# Axiom

> A local-first desktop AI coding assistant, inspired by Codex.

Axiom is a desktop application that brings the power of AI coding assistants to your local machine. Built with Tauri, React, and Rust, it provides a secure, fast, and private coding experience.

## Features

- **Chat Interface**: Natural language conversation with AI models
- **Workspace Awareness**: File system integration for context-aware assistance
- **File Editing**: Read, write, and patch files with preview
- **Terminal Execution**: Run commands with streaming output and confirmation
- **Session Management**: Persistent conversations with full history
- **Safety First**: Multi-layer security model for all risky operations

## Tech Stack

| Layer             | Technology               |
| ----------------- | ------------------------ |
| Desktop Framework | Tauri 2                  |
| Frontend          | React 18 + TypeScript    |
| Styling           | Tailwind CSS + shadcn/ui |
| State Management  | Zustand                  |
| Backend           | Rust                     |
| Database          | SQLite                   |
| Build Tool        | Vite                     |

## Quick Start

### Prerequisites

- Node.js 18+
- pnpm 8+
- Rust 1.70+
- Visual Studio Build Tools (Windows)

### Installation

```bash
# Clone the repository
git clone https://github.com/your-org/axiom.git
cd axiom

# Install dependencies
pnpm install

# Start development
pnpm tauri dev
```

## Project Structure

```
axiom/
├── src-tauri/          # Rust backend (Tauri main process)
├── src/                # Frontend (React)
├── tests/              # Unit, integration, and E2E tests
├── docs/               # Product, requirements, architecture docs
└── scripts/            # Build and utility scripts
```

## Documentation

- [Product Definition](docs/product.md)
- [Requirements](docs/requirements.md)
- [Architecture Decisions](docs/architecture.md)
- [Project Structure](docs/structure.md)
- [Development Guide](docs/development.md)

## License

MIT
