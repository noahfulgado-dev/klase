<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="public/klase-logo-dark.svg">
    <img src="public/klase-logo.svg" width="240" alt="Klase.">
  </picture>
</p>

<p align="center"><strong>Academic records for teachers.</strong></p>

Klase is a full-stack web application for organizing classes, tracking student grades, and producing print-ready report cards — without spreadsheets or paper forms.

Built with [Laravel for Rust](https://laravel.com/rust), Inertia.js, React, TypeScript, and Tailwind CSS.

## Features

### Class and gradebook workspace

- Create classes with a subject name, section, and school year.
- Add students to a class and manage each class's gradebook from one dashboard.
- Encode written work, performance task, and quarterly exam scores for quarters 1–4.
- Configure grading weights per class (default: 30% written work, 50% performance tasks, 20% quarterly exam; weights must total 100%).
- Automatically calculate final grades and descriptors (`Outstanding`, `Very satisfactory`, `Satisfactory`, `Fairly satisfactory`, `Did not meet expectations`).
- Track class averages, encoding progress, and students with missing grade components.
- Export a quarterly class record as a PDF.

### Report cards

- Generate a printable two-page A4 report card for each student.
- Choose between two templates per report card:
  - **DepEd** (`deped`, default) — the DepEd-style Learner's Performance Report with region, division, district, and municipality fields.
  - **Klase** (`klase`) — a Klase-branded report card that removes the DepEd seal and header fields while keeping the standard report card layout.
- Edit learner information, three-term subject grades (Term 1–3), final grades, remarks, monthly attendance (June–April), and certificate and signature details.
- Rename, remove, and restore default learning areas; removed subjects are excluded from averages and previews.
- Add, rename, and remove custom subjects in the Klase template, with their own grade rows.
- Preview changes live and print directly from the browser.
- Template selection, subject customizations, and grades are saved per student.

### Teacher accounts

- Register, sign in, sign out, and stay signed in with "Remember me".
- Login attempts are rate-limited.
- Each teacher can only view and modify their own classes, students, and report cards.

## Tech stack

| Layer         | Technology                                                    |
| ------------- | ------------------------------------------------------------- |
| Backend       | Rust, Laravel for Rust 0.4                                    |
| Frontend      | Inertia.js v3, React 19, TypeScript 5.9, Tailwind CSS v4      |
| Build tooling | Vite Plus, Laravel Vite plugin                                |
| Database      | PostgreSQL                                                    |
| Auth/session  | Session authentication with database-backed sessions and cache |
| Testing       | Laravel for Rust feature tests, Vite Plus (`vp check`), TypeScript |

## Getting started

### Prerequisites

- Rust toolchain (project requires Rust 1.99 or newer)
- Node.js `^22.18.0`, `^24.11.0`, or `>=26.0.0` and npm
- PostgreSQL

### Setup

1. Create a PostgreSQL database (the default configuration expects a database named `laravel`), or point `DATABASE_URL` at your own database.

   ```sh
   cp .env.example .env
   ```

2. Generate an application key:

   ```sh
   cargo run -- key:generate
   ```

3. Run the database migrations:

   ```sh
   cargo run -- migrate
   ```

4. (Optional) Seed demo data:

   ```sh
   cargo run -- db:seed
   ```

5. Install frontend dependencies and start the development environment:

   ```sh
   npm install
   npm run dev
   ```

   `npm run dev` starts the Rust server, queue worker, and Vite dev server together. Open <http://localhost:8000>.

> If the `laravel` CLI is installed, you can replace `cargo run -- <command>` with `laravel <command>` (for example, `laravel migrate`).

### Demo account

The database seeder creates a demo teacher with five classes, sample students, and quarter 1–2 grades:

| Email            | Password   |
| ---------------- | ---------- |
| `demo@klase.test` | `password` |

## Available commands

| Task                              | Command                                         |
| --------------------------------- | ----------------------------------------------- |
| Start server, queue, and Vite     | `npm run dev`                                   |
| Run a Laravel for Rust command    | `cargo run -- <command>` or `laravel <command>` |
| Run database migrations           | `cargo run -- migrate`                          |
| Seed the database                 | `cargo run -- db:seed`                          |
| Run the Rust test suite           | `cargo test`                                    |
| Lint Rust code                    | `cargo clippy --all-targets`                    |
| Format Rust code                  | `cargo fmt`                                     |
| Typecheck the frontend            | `npm run types:check`                           |
| Lint and format the frontend      | `npm run check` / `npm run check:fix`           |
| Build production assets           | `npm run build`                                 |
| Build SSR assets                  | `npm run build:ssr`                             |
| Run the SSR server                | `npm run ssr`                                   |

## Project structure

```text
.
├── src/
│   ├── app.rs              # Application bootstrap, middleware, migrations
│   ├── http/
│   │   ├── handlers/       # Resource-oriented request handlers
│   │   └── middleware/     # Inertia shared props and app middleware
│   ├── models/             # User, Classroom, Student, Grade, ReportCard
│   ├── routes/             # Web, API, and channel routes
│   └── support/            # Shared helpers (including PDF rendering)
├── database/
│   ├── migrations/         # Forward-only schema migrations
│   └── seeders/            # Demo teacher and classroom data
├── resources/
│   ├── css/                # Tailwind theme and print styles
│   ├── js/
│   │   ├── components/     # Dashboard, marketing, and report card UI
│   │   └── pages/          # Inertia pages
│   └── views/              # Root Inertia template
├── tests/                  # Feature tests for auth, classes, grades, and report cards
├── .github/workflows/      # CI pipeline
├── Cargo.toml
└── package.json
```

## Testing and quality checks

Run the full verification suite locally:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

GitHub Actions runs the same checks on every push and pull request, with a PostgreSQL service for the Rust test suite.

## License

Released under the MIT License. See [LICENSE.md](LICENSE.md) for details.
