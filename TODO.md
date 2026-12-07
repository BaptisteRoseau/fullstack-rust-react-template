# TODO

- [ ] Make CI images run as a user

- [ ] CICD improvements
    - [ ] Rules/Templates -> Move to jobs directly if used 1 time
    - [ ] Find a good way to reorganize files
    - [ ] Simplify README -> into a Skill for what needs to become skill documentation

- [ ] Better way to store documentation & plans

- [ ] Import-linter
    - [ ] Cargo deny
    - [ ] Similar well-known tool for typescript ?

- [ ] Agents:
    - [ ] Manager
    - [ ] Developper
    - [ ] Product Manager
    - [ ] Technical Reviewer
    - [ ] Product Reviewer

- [ ] Rename `crates` into `backend`
- [ ] Remove cspell/typos

- [x] Make openapi2skill write markdownlint-passing files
- [x] Payment trait
- [ ] Management commands binary
- [ ] Removed code memory (file with the commit IDs + one-liner of the deleted features/backends)
- [ ] Permission management (create/update/read/delete - user/file..)
- [ ] Atomic transactions instead of write lock for database calls
- [ ] Custom Linter:
    - [ ] db should always commit
    - [ ] app_core should always use app_core models in/out (same for each other layer)
- [ ] Split read/write operations for Storage backend (similar to database)

## Infra

- [ ] Set-up and configure Grafana Alloy
    - [x] Scrape system metrics
    - [x] Scrape system logs
    - [x] Scrape Docker metrics
    - [x] Scrape Docker logs
    - [ ] Scrape Kubernetes metrics
    - [ ] Scrape Kubernetes logs
    - [ ] Find other interresting metrics to be scrapped
- [ ] Remove network connection for Homepage
- [ ] Test out docker image builds, docker compose, kubernetes
- [ ] Make Nix flake and NixOS image

### Kubernetes

- [ ] Use cluster DNS names for pods, use https instead of http
- [ ] Better cleanup of migration pod
- [ ] More realist expectation of memory requirements

## Other

- [ ] Make a draw.io schema of production environment in the documentation
- [ ] Enforce some paragraphs convention in the README.nd files (make a skill) -> `Layout`, `Rules`, `Conventions`
- [ ] Remove CLAUDE.md symlinks

- [ ] Skills
    - [x] Write a skill
    - [x] Write a README
    - [ ] Simplifyier
    - [ ] Adding a new tool -> look for linters, formatters, tests, config etc..
    - [ ] Infra skilsl ?

- [ ] Add cargo target env variable in the debug container
- [ ] SQL-based backend for Database
    - [ ] Use as a Drop-in replacement for Postgres/SQlite/MyQSL.. -> Then use SQLite as the database exposed mock
    - [ ] Use a Database mock to replace the @crates/app_core/src/api_key.rs tests

- [ ] Add a mention or a tag in the Rust crates to tell whether they are for testing/traits/utils
- [ ] Make an MCP crate with Rust macros (similar to the API layer)
- [ ] Smart formatter (formatter based on git diff to know wich formatter to apply)

- [ ] Agents (implementer, reviewer, planner, pentester..)
- [ ] Use Grafana Alloy instead of node_exporter (can also get docker logs, system logs as well as metrics)
    - [ ] See use cases: <https://github.com/grafana/alloy-scenarios>
    - [ ] Add Loki instances + add alloy configuration + add it in Nix prod

- [ ] PDF size optimizations (search for a crate -> add into compression/)
- [ ] Un-flatten the backend crates (rename it "backend" again -> macros/services etc..)
- [ ] See how to properly handle reactivity on the frontend (use container classes ? Add another optionnal .scss file and include it ? Use variables from the theme constants ?)

- [ ] Markdownlint + Markdownlink script
- [x] Nix flake (for development)
    - [x] Rust
    - [x] Bun
    - [ ] All linters
    - [ ] Docker
    - [ ] K3D
    - [ ] Kube
    - [ ] Rust tools

- [ ] Apply scripts/ensure_created_at_and_updated_at.sql at the end of migrations
- [ ] Make/verify DB migrations transactions (if one breaks, nothing is commited)

- [x] Standardize skills prefix (doc/git/backend/frontend/infra)

## Error management

- [ ] Include dev debug errors in the response in debug mode (release should not even have the debug field in the response (#[debug_assertion] ?))
- [ ] Add an utoipa model for the rate limiter
- [ ] Add hooks on errors ?

## AI infra & Frontend

- [ ] Cleanup the react-structure.md file
    - [ ] Adapt to target architecture
    - [ ] Split into skills
    - [ ] Mention the skills in the AGENTS.md and README.md
    - [ ] Merge frontend/docs into it

- [ ] Make a skill to use `plop` and adapt [frontend/generators/component] to match the target template
- [ ] Tell existing skills to use `plop`

## Backend

- [ ] Refine error handling to have client-facing and internal errors
    - [ ] Avoid creating new boxes every time we convert an error ?
    - [ ] Find a way to factorize openapi specs for error responses
    - [ ] Create endpoint-specific error response schemas
- [ ] Add the file name to the upload/download endpoint using the file metadata (currently downloading a blob) (See how it's done in the file storage PoC)
- [ ] Standardize API tests
- [ ] Use transaction/rollback in setUp/tearDown for tests

- [x] Nix & k3s infra
- [x] oxaria integration

- [ ] Cache uuid <-> username in Redis ?
- [ ] use username as slug ?

- [ ] Snippets/tool to make templates (extractors, db queries etc..) (Wait for a final state of the related codebase)

## Milestones

### Current

1. [x] Fix SQLx migrations
2. [x] Generate Rust models from SQLx
3. [ ] Build or use a CRUD macro trait for Rust models
    - Make sure keys and values are explicitly stated in the request, not \*, to avoid breaking the app upon table alteration
4. [x] Make a script to generate the models
5. [ ] Add CRUD macros to the models
6. [x] Create a Database trait
7. [ ] Implement CRUD handler in Database trait
8. [x] Make a script to generate SQLx static file for offline sqlx compilation
9. [x] Change license to non-commercial

### Database Layer

- [x] Set-up a database with two users: read_write and read_only
- [x] Create the first sqlx migration with a table containing the users
    - [x] Move the created_at/updated_at function to the first migration
- [x] Generate backend Rust database models for the User
- [ ] Make your own dyn-compatible CRUD macro (fork <https://docs.rs/sqlx-crud/latest/sqlx_crud/traits/trait.Schema.html>)
- [x] Use a script to generate the database models: <https://github.com/jayy-lmao/sql-gen?tab=readme-ov-file>
- [x] Set up a database with two users: read_write and read_only
- [x] Create the first sqlx migration with a table containing the users
    - [x] Move the created_at/updated_at function to the first migration
- [x] Generate backend Rust database models for the User
- [x] CRUD macro (see something like <https://docs.rs/sqlx-crud/latest/sqlx_crud/traits/trait.Schema.html>)
- [x] Use a script to generate the database models: <https://github.com/jayy-lmao/sql-gen?tab=readme-ov-file>
- The two previous milestones should allow you to make the database crate basic CRUD functionalities across all tables trivial, so that you can focus on the more interesting ones :D
- [x] Split database into multiple traits then use T1 + T2 + T3 .. to avoid having a giant one.
- [ ] Atomic transactions support (transactions)

### API Layer

- [x] Set a request ID for logging purposes
- [ ] Use slugs instead of IDs whenever possible
- [ ] Implement an actual CORS middleware
- [x] Add compression middleware
- [x] Add tracing middleware (set sensitive headers before)
- [x] Add timeout middleware
- [x] Add Swagger UI & openapi.json
    - [x] Add categories in the Swagger UI (Auth, Storage...)
    - [x] Add auth support and auth documentation in the swagger UI
    - [ ] Fix the OIDC documentation (currently not usable)
- [x] Add rate limiter middleware
- [x] Aggregate middlewares cleanly
- [ ] Convert `app_core` models to API models and vice-versa
- [x] Add error handling middleware & global error conversion
- [x] Trace errors & normalize error response
- [ ] Support both JSON & Protobuf from the same handler (based on the `Accept` header)
- [ ] Add an MCP crate (similar to the API crate), merge it in the router
- [ ] Better health checks (see kube probes (startup/ready/alive))
- [ ] Pagination standardization
- [ ] API routes standards (GET is always for multiple objects with pagination, POST/PUT/DELETE are for 1 item only with IDs or slugs, when to use ID vs when to use slug, etc..)

### Testing, CI/CD, Docker and scripts

- [x] Fix all docker images creation
- [x] Fix all docker-compose files, services & interaction
- [x] Fix scripts for test execution, audit & licenses
- [x] Add formatting checker script
- [x] Add sqlx JSON schema generation from migration scripts and blank container
- [ ] Add generated models checker (expected vs actual)
- [ ] Add database crate models generation from sqlx JSON schema checker (expected vs actual)
- [ ] Integrate everything into GitLab CI
- [ ] Integrate everything into GitHub CI
- [x] Automatically build containers
- [ ] Fuzz-testing from the OpenAPI spec (main)
- [ ] Build documentation using redocly
- [x] Accessibility checks on the frontend
- [x] Add Mailhog for local development
- [x] Add unit & integration tests using testcontainers when necessary
- [x] Use chef and proxies to avoid re-downloading/compiling everything on every CI run

### Security

- [ ] Hasicorp Vault integration to store & rotate secrets
- [ ] Harden Keycloak realms

### Frontend

- [x] Build React mainstream architecture (component/pages/controllers)

### Core and authentication - API

- [x] Select authentication service (Keycloak)
- [x] Use JWT & auto-rotate

### User Management & Information Update (back & front)

- [x] User Dashboard
- [x] API to update user information (/me, not /user/id)

### Storage layer

- [x] Select S3-compatible backend service (Seaweedfs)
- [ ] Write the trait
    - [ ] full fledge s3 API
    - [ ] Allow the selection of a bucket
    - [ ] Create fake IDs that can be serialized/deserialized easily (base64 ?)
- [ ] Handle ownership and access
- [ ] Write middleware that handles file metadata & compression
    - [ ] meta: filename, type, owner & access
    - [x] gzip compression by default
    - [x] caesium image optimizer
    - [ ] pdf file compression (see <https://github.com/yfedoseev/pdf_oxide/tree/main>)
- [ ] Add benchmarks and use testcontainers to set them ups

### Payment Gateway

- [x] Create crate, write trait
- [ ] Use Stripe integration (frontend embedding + backend IPN)

### Invoices & Payment User information and update

- [ ] Invoice template & builder
- [ ] European invoice API integration
- [ ] IPN notification handler
- [ ] Invoice upon instant payment
- [ ] Send invoices by mail automatically
- [ ] Store PDFs into Storage

### Documentation

- [x] README.md in every directory explaining best practices of said directory
- [x] Skills for everything that is satisfying enough long-term
    - [x] Endpoint writing
    - [x] Config entries
- [ ] `doc/dev` for developer documentation (+ Redocly)
- [ ] `doc/userguide` for end-user
- [x] CLAUDE.md and other LLM templates
- [ ] Redaction simplifier
- [ ] Git workflow

- [ ] User guide (.md -> site): https://pandoc.org/
    - [ ] Include screenshots and page href links
- [ ] API documentation (openapi -> site): redocly
- [ ] Developper documentation ??? (schemas ? Is it usefull at all ?)
- [ ] Crates documentation generation (free so might as well add it to the developper docs..)

### Extras

- [ ] Add a management CLI binary -> bound to `api_core` handlers
- [ ] Add a development management tool (to replace the different plain shell scripts)
- [x] Grafana Alloy integration
- [ ] Pre-built Grafana dashboards
- [ ] Performance benchmarks
- [x] Kubernetes manifests
- [x] Nix flake (Docker & Prometheus & Kubernetes)
- [ ] Infra agent integration (MCP Gateway ?) read-only for every service (Backend, Postgres)
    - [ ] Ask for write operations
- [ ] Admin Dashboard ?

## Pricing & Licensing

- [ ] Remove from GitHub:
    - [ ] Put it on your own website: it should be navigable like gitlab/github
    - [ ] To be able to clone it: user has to be logged-in
    - [ ] Insert a UUID per clone (save IP, user agent, location, and everything)
