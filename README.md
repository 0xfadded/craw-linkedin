# craw-linkedin

A CLI tool written in Rust to crawl your LinkedIn connections and export their contact info (email, phone numbers, etc.) to an Excel file.

## Prerequisites

- Rust (cargo)

## Building the application

To build the executable for your platform:

```sh
# For your current platform (Windows / macOS / Linux)
cargo build --release
```

The compiled binary will be located in `target/release/app` (or `app.exe` on Windows).

## Running the application

```sh
# Run using cargo
cargo run --release

# Or run the binary directly
./target/release/app
```

When you run the tool, you will be prompted to enter your LinkedIn cookies:
- `li_at` cookie
- `JSESSIONID` cookie

You can find these cookies by opening LinkedIn in your browser, opening Developer Tools (F12) -> Application -> Cookies -> `https://www.linkedin.com`.

The tool will fetch your 1st-degree connections and their contact info, and then generate a `linkedin_contacts.xlsx` file in the current directory.
