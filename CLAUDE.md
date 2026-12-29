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
- **Database**: PostgreSQL 16 + SQLx 0.8 (mostly compile-time-checked `sqlx::query_as!` macros; dynamic search/sort uses runtime `query_as` + `QueryBuilder`)
- **Authentication**: JWT (jsonwebtoken 9.3) + bcrypt 0.17
- **Money**: rust_decimal for prices/costs
- **Architecture**: Independent module in `api-server/`, can be deployed standalone
- **Features**: RESTful API, RBAC permissions, tiered pricing engine, CORS, logging middleware

### Desktop
- **Framework**: Tauri v2
- **Mode**: Embeds API server on startup (configurable)
- **Integration**: Shared Cargo workspace

## Development Commands

### Frontend / Dev Stack
```bash
pnpm dev              # Full stack: API server + Vite web (node scripts/dev.js full)
pnpm dev:web          # Vite web only (node scripts/dev.js web)
pnpm dev:api          # API server only (node scripts/dev.js api)
pnpm dev:tauri        # tauri dev (Tauri + frontend)
pnpm build            # Build frontend (vite build → ./build)
pnpm check            # svelte-check type checking
pnpm lint             # ESLint
pnpm format           # Prettier format
pnpm format:check     # Check formatting
```

### Desktop Application
```bash
pnpm tauri dev        # Start Tauri (Tauri embeds api-server on setup)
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
sqlx migrate run  # DATABASE_URL comes from the environment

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
  - Wraps all `/app/*` routes with `MainLayout` (`useLayout={true}`)
  - Auth + permission guards in `src/routes/app/+layout.ts` (`ssr = false`, SPA): redirects to `/login?redirect=…` if not logged in; checks `<segment>:read` and redirects to `defaultAppHref` on insufficient permission
- App routes under `src/routes/app/*/+page.svelte`: dashboard, products, categories, tags, inventory, suppliers, orders, customers, customer-groups, pricing-rules, quick-query, users, settings. (`orders` is a frontend-only page — no backend route/repository yet.)
- Navigation data centralized in `src/lib/navigation/app-nav.ts` (`AppNavKey`, `appNavItems`, `allAppNavKeys`, `defaultAppHref = "/app/dashboard"`)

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
- Password hashing with bcrypt `DEFAULT_COST` (cost 12)
- Token expiration via `JWT_EXPIRATION` env var. Code default (`Config::from_env`/`embedded`) is `3153600000`s (~100 years); `.env.example` sets `86400`.

**Frontend (`src/lib/auth/auth.ts`)**:
- Svelte writable store `auth` with `isLoggedIn`, `permissions`, `user` state
- Persisted to localStorage key `auth`; JWT stored separately under `auth_token`; cross-tab sync via storage events
- `login({ permissions?, user })` (user required; omitted permissions → `allAppNavKeys`) and `logout(skipBackend?)` helpers
- `auth:unauthorized` window event (dispatched by client on 401) triggers logout
- API client in `src/lib/api/client.ts` handles token injection

**API Client (`src/lib/api/client.ts`)**:
- **Dynamic API URL resolution**:
  - Tauri mode: Calls `get_api_url` command to get actual server port (handles port conflicts)
  - Browser mode: Uses `VITE_API_URL` environment variable or defaults to `http://localhost:3000/api`
  - Automatically detects environment via `__TAURI_INTERNALS__` presence
- `apiRequest<T>()` - Generic HTTP client with auth header injection; Zod runtime validation on most responses (`./schemas`)
- `loginApi()` / `logoutApi()` / `getMeApi()` - auth endpoint wrappers
- Error handling with `ApiError` class; 403 messages translated to Chinese via `getReadablePermission()`

**Integration Flow**:
1. User submits login form (`src/routes/login/+page.svelte`)
2. Frontend calls `loginApi(username, password)`
3. Backend validates credentials, returns JWT + user info
4. Frontend stores token in localStorage
5. Frontend updates auth store with permissions
6. Protected routes use auth middleware to validate JWT

### UI Components

Organized under `src/lib/components/`:
- `ui/` - shadcn-svelte primitives
- `app-sidebar/` - sidebar navigation (`nav-main.svelte` permission-filters menu)
- `custom/` - business dialogs + reusable `crud-page.svelte` (generic CRUD page driver), pickers, form dialogs per resource, CSV import, tier-price/pricing-rule managers
- `MessageBox.svelte` - Global alert/confirm/toast system

**Message Box Utilities** (`src/lib/utils/message-box.ts`):
- Custom event-based dialogs: `messageBox.alert()`, `messageBox.confirm()`
- Toast notifications: `messageBox.toast.success/error/info/warning()`

### Error Handling

Global error boundary in `src/lib/utils/error-boundary.ts`, initialized from `src/routes/+layout.svelte` (`errorBoundary.init()` in `onMount`):
- Captures `window.error` and `window.unhandledrejection` events
- De-duplicates repeated errors within 2 second window
- Displays via `messageBox.toast.error()`
- SvelteKit `handleError` hook in `src/hooks.client.ts` logs client errors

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
  - Standalone: `cargo run` (`Config::from_env`) starts HTTP server on port 3000 (auto-fallback to 3009)
  - Embedded: Tauri calls `ApiServer::start(Config::embedded(..))` from `lib.rs`
- **Layers**:
  - API: Axum routes, middleware (CORS, auth, logging)
  - Services: Business logic (`AuthService` JWT/bcrypt, `PricingEngine`)
  - DB: SQLx repositories, models
  - DTOs: Request/response types
- **Configuration**: `Config::from_env()` for standalone, `Config::embedded()` for Tauri

**Tauri Integration (`src-tauri/src/lib.rs`)**:
- `setup` hook spawns async task starting embedded server via `ApiServer::start(Config::embedded(database_url, jwt_secret))`
- DB URL / JWT secret from env or hardcoded dev defaults; server stored in app state (`Arc<Mutex<Option<ApiServer>>>`)
- Commands: `get_api_url` (returns `http://127.0.0.1:{port}/api`), `greet`

### Database (PostgreSQL + SQLx)

**Schema**: single migration `api-server/migrations/20250101000000_init.sql` (full schema; no incremental migrations).
- `users` table: id, username, password_hash, permissions (JSONB, default `'[]'`), timestamps. No customer_group_id (customer groups are a separate entity; `Customer` has `customer_group_id`).
- Permissions stored as JSONB string array (e.g., `["*"]` for admin, `["products:read", "orders"]` for limited)
- Postgres enums: `target_type_enum`, `scope_enum`, `modifier_type_enum` (pricing system)

**Repositories (`api-server/src/db/repositories/`)**: one module per resource (categories, customers, customer_groups, inventory_records, pricing_rules, product_units, product_unit_tags, products, suppliers, tags, tier_prices, users) + `traits.rs`, `macros.rs`.
- Each is a unit struct with associated fns, e.g. `UserRepository::find_by_username/find_by_id/create/update_permissions/update_password/delete`
- Mostly compile-time-checked `sqlx::query_as!` macros (requires live DB or `cargo sqlx prepare`); paged search/sort builds dynamic SQL via runtime `query_as`/`QueryBuilder` and the shared `SearchableRepository` trait (`traits.rs`). `users`/`inventory_records` repos are runtime-query-only.

**Models (`api-server/src/db/models.rs`)**:
- `User` with `get_permissions()` and `has_permission()` helpers
- Pricing models: `CustomerGroup` (hierarchical via `parent_group_id`), `TierPrice`, `PricingRule` (9-tier priority via `calculate_priority()`), enums `TargetType`/`Scope`/`ModifierType`
- Monetary fields use `rust_decimal::Decimal`; derive `FromRow`, `Serialize`, `Deserialize`

**Development Setup**:
1. `docker-compose up -d` - Start PostgreSQL
2. Migrations run automatically on server startup (`db::run_migrations` in `ApiServer::start`); for manual runs use `sqlx migrate run`
3. `init.sql` seeds admin user `admin`/`admin123` with `["*"]` permissions (plus demo customer groups/customers/categories/products)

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
- `auth_middleware` (`api-server/src/api/middleware/auth.rs`) validates JWT and inserts `Claims` into request extensions for all protected routes
- Handlers extract `Extension(claims): Extension<Claims>` and call `check_permission(&claims, "resource:action")?` (from `middleware::auth`) at handler start
- Returns `403 Forbidden` ("Requires permission: …") if check fails
- `/users/*` is additionally wrapped with `require_admin` (requires `*`)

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

**Permission Mappings** (per-handler `check_permission`, resource:action with standard CRUD actions): `categories`, `products`, `product_units`, `tags`, `suppliers`, `customers`, `customer_groups`, `inventory_records`, `tier_prices`, `pricing_rules`. Users: admin-only (`*` via `require_admin`).

Note: frontend route-guard derives the permission from the URL segment (`/app/<seg>` → `<seg>:read`); backend handlers use their own literals. Confirm both sides match when adding a resource (e.g. URL `customer-groups` vs nav key `customer_groups`).

#### Frontend Permission Enforcement

**Route Guards** (`src/routes/app/+layout.ts`): check `<segment>:read` for route access (`/app/categories` → `categories:read`); redirect to `defaultAppHref` on insufficient permission.

**Menu Filtering** (`src/lib/components/app-sidebar/nav-main.svelte`): `$derived` filter of `appNavItems` by `<key>:read` via `hasPermission()` (only accessible items shown).

**Permission Storage**: auth store (`src/lib/auth/auth.ts`), persisted to localStorage key `auth` (permissions as string array); JWT under `auth_token`; cross-tab sync via storage events.

#### Adding New Permissions

When adding a new resource (e.g., "shipments"):

1. **Backend**: `check_permission(&claims, "shipments:read")?` (etc.) in each handler
2. **Frontend**: add `"shipments"` to `AppNavKey` + `appNavItems` + `allAppNavKeys` in `src/lib/navigation/app-nav.ts`. The nav key and the `/app/<segment>` URL segment must match (guard derives the permission from the URL segment).
3. **Database**: grant via `UPDATE users SET permissions = '["shipments:read","shipments:create"]'::jsonb WHERE id = $1;`
4. Route guard + menu filter then apply `shipments:read` automatically.

### Configuration Notes

- **Frontend**: Vite dev on port 1420 (HMR on 1421), but can run on any port
- **API Server**:
  - Default port 3000 (`SERVER_PORT`), host `127.0.0.1` (`SERVER_HOST`; set `0.0.0.0` for LAN)
  - **Auto port fallback**: `ApiServer::start` tries 10 ports starting at `SERVER_PORT` (3000–3009) until one binds
  - Actual port exposed via `ApiServer.port`; Tauri command `get_api_url` returns `http://127.0.0.1:{port}/api`
  - Config validation: `JWT_SECRET` must be ≥32 chars, `SERVER_PORT` ≥1024, `DATABASE_URL` must be a postgres URL
- **Database**: PostgreSQL 16 on port 5432 (`docker-compose.yml`; db/user/password = `crab_wholesale`/`crab_user`/`crab_password`)
- **CORS** (`api-server/src/api/middleware/cors.rs`, reads `CORS_MODE` env, default permissive):
  - `permissive` (default): allow any origin/method/header
  - `strict`: restrict to `CORS_ALLOWED_ORIGINS`
- **Dynamic API URL**:
  - Tauri: Frontend calls `get_api_url` command (no hardcoded URLs)
  - Browser: Set `VITE_API_URL` in `.env.local` for remote API
- Tauri app launches fullscreen; `frontendDist = ../build`; CSP allows localhost:1420/1421 (see `src-tauri/tauri.conf.json`)
- ESLint: Flat config with TypeScript + Svelte plugins
- Prettier: Svelte and Tailwind plugins
- Build artifacts: `build/` (frontend, adapter-static), `target/` (workspace Cargo build)
- Environment variables: `.env`/`.env.example`/`.env.lan.example` (API), `.env.local`/`.env.local.example` (frontend)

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
- `src/routes/login/+page.svelte` - Login page with API integration
- `src/routes/app/+layout.ts` - Route guards (auth + `<segment>:read` permission)
- `src/lib/auth/auth.ts` - Auth state + `hasPermission()`
- `src/lib/auth/permission-config.ts` - permission label / `getReadablePermission()`
- `src/lib/api/client.ts` - API client (JWT injection, Zod validation)
- `src/lib/api/schemas.ts` - Zod schemas + shared TS types
- `src/lib/navigation/app-nav.ts` - nav keys / items / `AppNavKey`

### Backend
- `api-server/src/lib.rs` - `ApiServer` (start/port-fallback/shutdown), embedded entry
- `api-server/src/main.rs` - Standalone server entry (`Config::from_env`)
- `api-server/src/api/mod.rs` - Axum router (all routes registered here)
- `api-server/src/config.rs` - `Config::from_env` / `Config::embedded`
- `api-server/src/services/auth.rs` - JWT (jsonwebtoken) + bcrypt logic
- `api-server/src/services/pricing.rs` - `PricingEngine` (9-tier rule resolution)
- `api-server/src/db/repositories/` - per-resource SQLx repositories
- `api-server/migrations/20250101000000_init.sql` - full schema

### Configuration
- `.env.example` - API env template; `.env.lan.example` - LAN deployment
- `docker-compose.yml` - PostgreSQL 16 setup
- `Cargo.toml` (root) - workspace (`api-server`, `src-tauri`)
- `api-server/README.md`, `api-server/PRICING_EXAMPLE.md` - API/pricing docs

## Adding New Features

本项目提供了完整的开发指南，帮助你快速添加新功能。

### 开发文档

📘 **[开发指南 (docs/DEVELOPMENT_GUIDE.md)](docs/DEVELOPMENT_GUIDE.md)** - 详细的功能开发流程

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
1. 创建页面文件 `src/routes/app/<segment>/+page.svelte`
2. 在 `src/lib/navigation/app-nav.ts` 加 `AppNavKey` + `appNavItems` + `allAppNavKeys`(`+layout.ts` 自动按 `<segment>:read` 守卫,无需改守卫代码)
3. 后端为该资源加 `check_permission` literal,确保与 URL segment 命名一致
4. 更新用户权限到数据库

---

**详细说明请参考**: [docs/DEVELOPMENT_GUIDE.md](docs/DEVELOPMENT_GUIDE.md)
