# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A wholesale management application built as a Tauri desktop app with Svelte 5 frontend and independent Rust API backend. The project features a **reusable authentication and RBAC framework** that can be deployed standalone or embedded in Tauri. UI is primarily in Chinese.

### Deployment Modes

The application supports **two deployment modes**:

1. **Tauri Desktop App** (Full Features)
   - Embedded API server runs locally
   - Access to native features (file system, notifications, etc.)
   - Offline-capable (local database)
   - Auto-discovers API port via `get_api_url` command

2. **Pure Web Client** (Browser-Based)
   - Frontend deployed as static web app (Vite build)
   - Connects to remote API server via `VITE_API_URL`
   - No native features, browser-only capabilities
   - Requires network access to API server

**Key Design**: Frontend code is **environment-agnostic**. API URL resolution is automatic based on runtime environment.

## Tech Stack

### Frontend
- **Framework**: Svelte 5 (Runes API with `$props`, `$state`, `$derived`, `$effect`)
- **Routing**: SvelteKit (file-based routing in `src/routes/`)
- **Mode**: SPA mode with adapter-static (no SSR)
- **Styling**: Tailwind CSS 4 with shadcn-svelte components
- **Build Tool**: Vite 7
- **Package Manager**: pnpm

### Backend (API Server)
- **Framework**: Axum 0.8 (Rust async web framework)
- **Database**: PostgreSQL 16 + SQLx 0.8 (compile-time checked queries)
- **Authentication**: JWT (jsonwebtoken 9.3) + bcrypt 0.16
- **Architecture**: Independent module in `api-server/`, can be deployed standalone
- **Features**: RESTful API, RBAC permissions, CORS, logging middleware

### Desktop
- **Framework**: Tauri v2
- **Mode**: Embeds API server on startup (configurable)
- **Integration**: Shared Cargo workspace

## Development Commands

### Frontend
```bash
pnpm dev              # Frontend dev server only
pnpm build            # Build frontend
pnpm check            # Type checking
pnpm lint             # ESLint
pnpm format           # Prettier format
pnpm format:check     # Check formatting
```

### Desktop Application
```bash
pnpm tauri dev        # Start Tauri (embeds API server + frontend)
pnpm tauri build      # Build production app
```

### API Server (Standalone)
```bash
cd api-server
cargo run             # Run standalone API server
cargo build --release # Build release binary
cargo test            # Run tests
```

### Database
```bash
# Start PostgreSQL
docker-compose up -d

# Run migrations
cd api-server
DATABASE_URL=postgresql://crab_user:crab_password@localhost:5432/crab_wholesale sqlx migrate run

# Create new migration
sqlx migrate add migration_name
```

## Architecture

### Routing & Navigation

- **SvelteKit** file-based routing in `src/routes/` directory structure
- SPA mode (no SSR) using `@sveltejs/adapter-static`
- Route structure:
  - `+layout.svelte` - Root layout (global error handling, DevTools)
  - `+page.svelte` - Page components
  - `+layout.ts` - Layout load functions (route guards)
  - `+error.svelte` - Error/404 page
- Root layout at `src/routes/+layout.svelte` handles:
  - Global error boundary initialization
  - Application-wide DevTools
- App layout at `src/routes/app/+layout.svelte`:
  - Wraps all `/app/*` routes with `MainLayout`
  - Authentication guards in `+layout.ts` (redirects to `/login` if not authenticated)
  - Permission checks before route access
- App routes live under `src/routes/app/*/+page.svelte`: dashboard, inventory, orders, customers, settings, products, suppliers
- Navigation data centralized in `src/lib/navigation/app-nav.ts`

### Layout System

`MainLayout.svelte` (`src/lib/layout/MainLayout.svelte`):
- Conditionally renders with or without sidebar based on `useLayout` prop
- Uses shadcn-svelte Sidebar components (`$lib/components/ui/sidebar`)
- Includes global `Toaster` and `MessageBox` components
- Header component with app-specific navigation

### Authentication & API Integration

**Backend (API Server)**:
- JWT-based authentication (`api-server/src/services/auth.rs`)
- POST `/api/auth/login` - Login with username/password, returns JWT token
- GET `/api/auth/me` - Get current user info (requires Bearer token)
- Password hashing with bcrypt (cost 12)
- Token expiration configurable via `JWT_EXPIRATION` env var (default: 86400s)

**Frontend (`src/lib/auth/auth.ts`)**:
- Svelte writable store with `isLoggedIn` and `permissions` state
- Persists to localStorage with cross-tab synchronization
- `login({ permissions })` and `logout()` helper functions
- API client in `src/lib/api/client.ts` handles token injection

**API Client (`src/lib/api/client.ts`)**:
- **Dynamic API URL resolution**:
  - Tauri mode: Calls `get_api_url` command to get actual server port (handles port conflicts)
  - Browser mode: Uses `VITE_API_URL` environment variable or defaults to `http://localhost:3000/api`
  - Automatically detects environment via `__TAURI_INTERNALS__` presence
- `apiRequest<T>()` - Generic HTTP client with auth header injection
- `loginApi()` - Login endpoint wrapper
- `getMeApi()` - Get current user endpoint
- Error handling with `ApiError` class

**Integration Flow**:
1. User submits login form (`src/routes/login.svelte`)
2. Frontend calls `loginApi(username, password)`
3. Backend validates credentials, returns JWT + user info
4. Frontend stores token in localStorage
5. Frontend updates auth store with permissions
6. Protected routes use auth middleware to validate JWT

### UI Components

Organized under `src/lib/components/`:
- `ui/` - shadcn-svelte components (alert-dialog, avatar, breadcrumb, button, card, dialog, dropdown-menu, input, label, separator, sheet, sidebar, skeleton, sonner, tooltip)
- `app-sidebar/` - App-specific sidebar navigation components
- `MessageBox.svelte` - Global alert/confirm/toast system

**Message Box Utilities** (`src/lib/utils/message-box.ts`):
- Custom event-based dialogs: `messageBox.alert()`, `messageBox.confirm()`
- Toast notifications: `messageBox.toast.success/error/info/warning()`

### Error Handling

Global error boundary in `App.svelte`:
- Captures `window.error` and `window.unhandledrejection` events
- De-duplicates repeated errors within 2 second window
- Displays via `messageBox.toast.error()`

### Path Aliases

Configured in `vite.config.js`, `svelte.config.js`, and `tsconfig.json`:
- `$lib` → `./src/lib`
- Also configured in `components.json` for shadcn-svelte CLI

### Backend Architecture (Cargo Workspace)

**Workspace Structure**:
```
Cargo.toml (workspace root)
├── api-server/         # Independent API server crate
│   ├── src/
│   │   ├── api/       # Routes, middleware, error handling
│   │   ├── db/        # Models, repositories (SQLx queries)
│   │   ├── services/  # Business logic (auth, JWT)
│   │   ├── dto/       # Data transfer objects
│   │   ├── lib.rs     # Library entry (for Tauri embedding)
│   │   └── main.rs    # Standalone binary entry
│   └── migrations/    # SQLx database migrations
│
└── src-tauri/         # Tauri desktop app
    └── src/
        ├── lib.rs     # Integrates api-server on startup
        └── main.rs    # Entry point
```

**API Server (`api-server/`)**:
- **Independent module** - Can be deployed standalone or embedded
- **Dual mode**:
  - Standalone: `cargo run` starts HTTP server on port 3000
  - Embedded: Tauri calls `ApiServer::start()` from `lib.rs`
- **Layers**:
  - API: Axum routes, middleware (CORS, auth, logging)
  - Services: Business logic (AuthService with JWT/bcrypt)
  - DB: SQLx repositories, models
  - DTOs: Request/response types
- **Configuration**: `Config::from_env()` for standalone, `Config::embedded()` for Tauri

**Tauri Integration (`src-tauri/src/lib.rs`)**:
- Spawns async task in `setup` hook
- Starts embedded API server with `ApiServer::start(config)`
- Uses environment variables or defaults for database URL and JWT secret
- Manages server lifecycle (shutdown on app close)

### Database (PostgreSQL + SQLx)

**Schema (`api-server/migrations/`)**:
- `users` table: id, username, password_hash, permissions (JSONB), timestamps
- Permissions stored as JSONB array (e.g., `["*"]` for admin, `["dashboard", "orders"]` for limited)
- Migrations managed by SQLx CLI

**Repositories (`api-server/src/db/repositories/`)**:
- `UserRepository`: find_by_username, find_by_id, create, update_permissions, update_password
- Uses SQLx compile-time checked queries with `sqlx::query_as!` macro

**Models (`api-server/src/db/models.rs`)**:
- `User` struct with `get_permissions()` and `has_permission()` helpers
- Derived traits: `FromRow`, `Serialize`, `Deserialize`

**Development Setup**:
1. `docker-compose up -d` - Start PostgreSQL
2. `sqlx migrate run` - Run migrations
3. Default user: admin/admin123 with `["*"]` permissions

### RBAC Permission System

#### Permission Format Standard

The application uses a **unified permission format** across frontend and backend:

- **Format**: `resource:action` (e.g., `categories:read`, `products:create`)
- **Superuser**: `*` grants all permissions
- **Wildcard**: `resource:*` grants all actions on a resource (e.g., `categories:*`)

**Standard Actions**:
- `read` - View/list resources (GET requests)
- `create` - Create new resources (POST requests)
- `update` - Modify existing resources (PUT/PATCH requests)
- `delete` - Remove resources (DELETE requests)

**Examples**:
- `["*"]` - Admin with all permissions
- `["categories:read", "products:read"]` - Read-only access to categories and products
- `["categories:*", "products:read"]` - Full access to categories, read-only for products
- `["inventory:*"]` - Full access to inventory management

#### Permission Checking Logic

Both frontend and backend use **identical three-tier checking**:

1. **Superuser (`*`)**: If user has `*` permission, returns `true`
2. **Exact Match**: If user has exact permission (e.g., `products:read`), returns `true`
3. **Resource Wildcard**: If required is `products:read` and user has `products:*`, returns `true`

**Backend Implementation** (`api-server/src/dto/auth.rs`):
```rust
impl Claims {
    pub fn has_permission(&self, required: &str) -> bool {
        // 1. Superuser check
        if self.permissions.contains(&"*".to_string()) { return true; }
        // 2. Exact match
        if self.permissions.contains(&required.to_string()) { return true; }
        // 3. Wildcard match
        let resource = required.split(':').next().unwrap();
        if self.permissions.contains(&format!("{}:*", resource)) { return true; }
        false
    }
}
```

**Frontend Implementation** (`src/lib/auth/auth.ts`):
```typescript
export function hasPermission(required: string, userPermissions: Permission[]): boolean {
    if (userPermissions.includes("*")) return true;
    if (userPermissions.includes(required)) return true;
    const resource = required.split(":")[0];
    return userPermissions.includes(`${resource}:*`);
}
```

#### Backend Permission Enforcement

**Route Protection** (`api-server/src/api/routes/`):
- All API handlers extract `Extension(claims): Extension<Claims>` from request
- Call `check_permission(&claims, "resource:action")?` at handler start
- Returns `403 Forbidden` with specific permission error if check fails

**Example** (from `categories.rs`):
```rust
pub async fn list_categories(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<CategoryResponse>>, ApiError> {
    check_permission(&claims, "categories:read")?;
    // ... handler logic
}
```

**Permission Mappings**:
- Categories: `categories:read`, `categories:create`, `categories:update`, `categories:delete`
- Products: `products:read`, `products:create`, `products:update`, `products:delete`
- Suppliers: `suppliers:read`, `suppliers:create`, `suppliers:update`, `suppliers:delete`
- Customers: `customers:read`, `customers:create`, `customers:update`, `customers:delete`
- Inventory: `inventory:read`, `inventory:create`, `inventory:update`, `inventory:delete`
- Users: Admin-only (`*` permission required)

#### Frontend Permission Enforcement

**Route Guards** (`src/routes/app/+layout.ts`):
- Check `resource:read` permission for route access
- Example: `/app/categories` requires `categories:read`
- Redirects to default page if permission check fails

**Menu Filtering** (`src/lib/components/app-sidebar/nav-main.svelte`):
- Filters navigation items based on `resource:read` permission
- Uses unified `hasPermission()` function
- Only shows menu items user can access

**Permission Storage**:
- Stored in auth store (`src/lib/auth/auth.ts`)
- Persisted to localStorage as JSON array
- Cross-tab synchronized via storage events

#### Adding New Permissions

When adding a new resource (e.g., "orders"):

1. **Backend**: Add permission checks to route handlers
   ```rust
   check_permission(&claims, "orders:read")?;
   ```

2. **Frontend**: Add to `AppNavKey` type in `src/lib/navigation/app-nav.ts`
   ```typescript
   export type AppNavKey = "..." | "orders";
   ```

3. **Database**: Update user permissions
   ```sql
   UPDATE users SET permissions = '["orders:read", "orders:create"]' WHERE id = X;
   ```

4. **Routes**: Route guard automatically checks `orders:read` for `/app/orders`

5. **Menu**: Menu item automatically shown if user has `orders:read` permission

### Configuration Notes

- **Frontend**: Vite dev on port 1420 (HMR on 1421), but can run on any port
- **API Server**:
  - Default port 3000 (configurable via `SERVER_PORT`)
  - **Auto port fallback**: If port in use, tries 3001-3010 automatically
  - Returns actual port via `server.port` field
  - Tauri command `get_api_url` exposes actual URL to frontend
- **Database**: PostgreSQL on port 5432 (Docker Compose)
- **CORS**:
  - Development mode (default): Permissive, allows all origins/ports
  - Production mode: Set `CORS_MODE=strict` + `CORS_ALLOWED_ORIGINS`
- **Dynamic API URL**:
  - Tauri: Frontend calls `get_api_url` command (no hardcoded URLs)
  - Browser: Set `VITE_API_URL` in `.env.local` for remote API
- Tauri app launches in fullscreen mode (see `tauri.conf.json`)
- CSP configured to allow local development and API calls
- ESLint: Flat config with TypeScript + Svelte plugins
- Prettier: Svelte and Tailwind plugins
- Build artifacts: `dist/` (frontend), `src-tauri/target/` (Tauri), `api-server/target/` (API)
- Environment variables: `.env.example` (API), `.env.local.example` (frontend)

## Code Style Conventions

### Frontend
- Unused variables/args prefixed with `_` (enforced by ESLint)
- UI text primarily in Chinese (navigation, labels)
- Svelte 5 Runes API throughout (no legacy stores in components)
- Use `$effect` for reactive subscriptions, cleanup functions returned
- Component props via `$props()` destructuring

### Backend
- Rust 2021 edition
- Async/await with Tokio runtime
- Error handling with thiserror for custom errors
- Repository pattern for database access
- Service layer for business logic
- DTOs for API request/response

## Key Files Reference

### Frontend
- `src/routes/login.svelte` - Login page with API integration
- `src/routes/_module.svelte` - Route guards and auth checks
- `src/lib/auth/auth.ts` - Auth state management
- `src/lib/api/client.ts` - API client with JWT token handling
- `src/lib/navigation/app-nav.ts` - Permission definitions

### Backend
- `api-server/src/lib.rs` - API server library entry (embedded mode)
- `api-server/src/main.rs` - Standalone server entry
- `api-server/src/api/mod.rs` - Axum router setup
- `api-server/src/services/auth.rs` - JWT and bcrypt logic
- `api-server/src/db/repositories/users.rs` - User database queries
- `api-server/migrations/` - Database schema

### Configuration
- `.env.example` - Environment variable template
- `docker-compose.yml` - PostgreSQL setup
- `Cargo.toml` (root) - Workspace configuration
- `api-server/README.md` - API server documentation

## Adding New Features

本项目提供了完整的开发指南，帮助你快速添加新功能。

### 开发文档

📘 **[开发指南 (DEVELOPMENT_GUIDE.md)](DEVELOPMENT_GUIDE.md)** - 详细的功能开发流程

以添加**产品管理 (Products)** 功能为完整示例，涵盖：
- 数据库迁移
- 后端 API 实现（Model、Repository、DTO、Routes）
- 前端集成（API 客户端、页面、组件）
- 权限配置
- 测试验证
- 常见问题和进阶主题

### 快速开发流程

```
1. 数据库层 → 创建迁移、定义 Model、实现 Repository
2. 后端 API  → 创建 DTOs、实现 Routes、注册路由
3. 前端集成 → API 客户端、页面组件、状态管理
4. 权限配置 → 添加权限定义、配置路由守卫、更新导航
5. 测试验证 → 后端 API 测试、前端功能测试
```

### 简化版步骤

#### 添加业务 API 端点
1. 创建数据库迁移：`sqlx migrate add feature_name`
2. 添加 Model 到 `api-server/src/db/models.rs`
3. 创建 Repository 到 `api-server/src/db/repositories/`
4. 创建 DTOs 到 `api-server/src/dto/`
5. 实现 Routes 到 `api-server/src/api/routes/`
6. 注册路由到 `api-server/src/api/mod.rs`
7. 添加前端 API 调用到 `src/lib/api/client.ts`

#### 添加权限保护的路由
1. 创建页面文件到 `src/routes/app/`
2. 更新 `getRequiredPermission()` 到 `src/routes/_module.svelte`
3. 添加权限到 `AppNavKey` 到 `src/lib/navigation/app-nav.ts`
4. 更新导航菜单到 `appNavItems`
5. 更新用户权限到数据库

---

**详细说明请参考**: [DEVELOPMENT_GUIDE.md](DEVELOPMENT_GUIDE.md)
