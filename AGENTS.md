# AGENTS.md - Developer Guide for tauti-one

## Project Overview

- **Tech Stack**: Tauri v2 + React 19 + TypeScript + Vite
- **Package Manager**: pnpm
- **Frontend**: React with TypeScript, strict mode enabled
- **Backend**: Rust (Tauri)

## Build Commands

```bash
# Install dependencies
pnpm install

# Start development server
pnpm dev

# Build for production (runs TypeScript check + Vite build)
pnpm build

# Preview production build
pnpm preview

# Run Tauri commands
pnpm tauri <command>

# Tauri development (recommended for full app)
pnpm tauri dev

# Build Tauri app for distribution
pnpm tauri build
```

### Running Tests

No test framework is currently configured. If tests are added:
- **Vitest**: `pnpm vitest run` or `pnpm vitest run <test-file>`
- **Jest**: `pnpm jest` or `pnpm jest <test-file>`

### Type Checking

```bash
# Run TypeScript compiler check
pnpm tsc --noEmit

# Or use the build command which includes tsc
pnpm build
```

### Linting

No ESLint or Prettier is currently configured. If added:
- **ESLint**: `pnpm lint`
- **Prettier**: `pnpm prettier --write .`

---

## Code Style Guidelines

### TypeScript/JavaScript

#### General
- Use **ES2020+** features
- Enable strict mode in tsconfig.json
- Avoid `any`, use proper types
- Prefer functional components with hooks over class components

#### Imports
```typescript
// React imports
import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

// Local imports
import "./App.css";
import MyComponent from "./components/MyComponent";

// Type imports (if using inline type exports)
import type { MyType } from "./types";
```

#### Naming Conventions
- **Components**: PascalCase (e.g., `MyComponent.tsx`)
- **Functions/variables**: camelCase (e.g., `handleClick`, `userName`)
- **Constants**: SCREAMING_SNAKE_CASE for magic values (e.g., `MAX_RETRIES`)
- **Files**: kebab-case or PascalCase for components (e.g., `my-helper.ts` or `MyComponent.tsx`)
- **React Props**: camelCase with `on` prefix for event handlers

#### Types
- Always define explicit return types for functions
- Use interfaces for object shapes
- Use type aliases for unions/intersections
- Enable strict null checking

```typescript
// Good
interface User {
  id: string;
  name: string;
  email: string;
}

function getUser(id: string): Promise<User | null> {
  // ...
}

// Avoid
const getData = (x) => { ... }  // No type annotations
```

#### Error Handling
- Use try/catch for async operations
- Handle Tauri invoke errors appropriately
- Display user-friendly error messages

```typescript
async function handleSubmit() {
  try {
    await invoke("greet", { name });
  } catch (error) {
    console.error("Failed to greet:", error);
    setError("Failed to greet. Please try again.");
  }
}
```

#### React Patterns
- Use functional components with hooks
- Destructure props
- Use proper key props in lists
- Keep components small and focused

```typescript
// Good
interface ButtonProps {
  label: string;
  onClick: () => void;
  variant?: "primary" | "secondary";
}

function Button({ label, onClick, variant = "primary" }: ButtonProps) {
  return (
    <button className={`btn btn-${variant}`} onClick={onClick}>
      {label}
    </button>
  );
}
```

### CSS

- Use CSS Modules or standard CSS files imported in components
- Follow BEM naming for class names if using plain CSS
- Keep styles co-located with components when possible

### Rust (Tauri)

#### Naming
- Functions: snake_case (e.g., `greet_user`)
- Structs/Enums: PascalCase (e.g., `AppState`)
- Modules: snake_case

#### Commands
- Use `#[tauri::command]` attribute for exported functions
- Return `Result<T, String>` for error handling
- Keep commands simple and focused

```rust
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}
```

#### Error Handling
- Use `expect()` for unrecoverable errors (e.g., startup)
- Return `Result` types for recoverable errors to JavaScript

---

## Project Structure

```
tauti-one/
├── src/                    # React frontend
│   ├── assets/            # Static assets
│   ├── App.tsx            # Main app component
│   ├── main.tsx           # Entry point
│   └── *.css              # Component styles
├── src-tauri/             # Tauri/Rust backend
│   ├── src/
│   │   ├── lib.rs         # Library with Tauri commands
│   │   └── main.rs        # Entry point
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
├── package.json           # Node dependencies
├── tsconfig.json          # TypeScript configuration
├── vite.config.ts         # Vite configuration
└── index.html             # HTML entry point
```

---

## Important Configuration

### Tauri Configuration (src-tauri/tauri.conf.json)
- Dev URL: `http://localhost:1420`
- Build outputs to `../dist`
- Uses pnpm for frontend builds

### TypeScript Configuration
- Strict mode: enabled
- Module resolution: bundler
- JSX: react-jsx

### Vite
- Port: 1420 (fixed for Tauri)
- Clear screen disabled during dev
- Watches for file changes except src-tauri/

---

## Development Workflow

1. **Frontend-only dev**: `pnpm dev` (runs Vite dev server)
2. **Full Tauri dev**: `pnpm tauri dev` (recommended)
3. **Production build**: `pnpm tauri build`

### Adding New Dependencies

```bash
# Frontend (React)
pnpm add <package>
pnpm add -D <package>

# Tauri plugins
pnpm add @tauri-apps/plugin-<name>
# Then configure in src-tauri/Cargo.toml and lib.rs
```

---

## Notes for Agents

- Always run `pnpm build` or `pnpm tsc --noEmit` before committing
- Test changes with `pnpm tauri dev` for full integration
- Follow existing code patterns in the codebase
- Use TypeScript strict mode - do not use `any` type
- Keep components small and focused on single responsibility
