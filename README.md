# groq-chat

> **Just want to use the app?** 👉 See [How to use Groq Chat](how-to-use.md): download, get your API key, and start chatting in 5 minutes.

A small terminal chat client for the [Groq API](https://console.groq.com), written in Rust.
It reads your API key from a file, lists the chat models your key can use, and streams answers live.

This README is for developers who want to build, run, or change the code.

---

## Requirements

- **Rust** (stable): install it from https://rustup.rs, then check that it works with `cargo --version`
- **Git**
- A **Groq API key** from https://console.groq.com/keys

No other system libraries are needed. HTTPS uses `rustls`, so there's no OpenSSL dependency on any platform.

---

## Build and run locally

### 1. Clone the repository
```
git clone https://github.com/<your-username>/groq-chat.git
cd groq-chat
```

### 2. Add your API key
Create `api_key.txt` in the project folder (next to `Cargo.toml`) and paste your key into it.

```
groq-chat/
├── .github/workflows/release.yml
├── src/main.rs
├── Cargo.toml
├── api_key.txt      <- you create this (it's in .gitignore)
├── README.md
└── how-to-use.md
```

> `api_key.txt` is listed in `.gitignore`, so it won't be committed. Check `git status` before your first commit anyway.

### 3. Run it
```
cargo run            # debug build, quicker to compile
cargo run --release  # optimized build
```

### 4. Build a standalone executable
```
cargo build --release
```
The executable is written to `target/release/groq-chat` (`groq-chat.exe` on Windows).
The program looks for `./api_key.txt` in the folder you **run it from**, so copy `api_key.txt` next to the executable or start it from the project folder.

---

## Project structure

| Path | What it is |
|---|---|
| `src/main.rs` | The whole app: reading the key, listing models, choosing a model, the chat loop |
| `Cargo.toml` | Package info and dependencies (`reqwest`, `serde`, `serde_json`) |
| `.github/workflows/release.yml` | CI that builds release binaries when you push a version tag |
| `how-to-use.md` | Guide for end users, included in every release download |
| `.gitignore` | Keeps `target/` and `api_key.txt` out of git |

### How `main.rs` works
1. **`read_api_key`** reads `./api_key.txt` and trims spaces and newlines.
2. **`fetch_models`** calls `GET https://api.groq.com/openai/v1/models` and filters out models that can't chat. It hides model names containing `whisper` (speech-to-text), `tts` or `orpheus` (text-to-speech), and `guard` (safety classifiers).
3. **`choose_model`** shows a numbered menu.
4. **`send_chat`** sends the full conversation to `POST /openai/v1/chat/completions` with `stream: true`. It reads the server-sent events (`data: {...}` lines, ending with `data: [DONE]`) and prints the answer as it arrives.
5. **`run`** holds the chat history and handles the `/model`, `/clear`, and `/quit` commands.

Groq's API follows the OpenAI format, so the request and response types are small `serde` structs at the top of the file.

### Common changes
- **System prompt:** edit `SYSTEM_PROMPT` at the top of `main.rs`.
- **Key file location:** edit `KEY_FILE`.
- **Which models appear in the menu:** edit the filter list in `fetch_models`.
- **Request timeout:** edit `Duration::from_secs(120)` in `run`.

---

## Releasing a new version

Releases are built automatically by GitHub Actions (`.github/workflows/release.yml`).

1. Update `version` in `Cargo.toml` (for example `0.2.0`) and commit it.
2. Create a tag and push it:
   ```
   git tag v0.2.0
   git push origin v0.2.0
   ```
3. The workflow builds for **Linux x86_64**, **Windows x86_64**, **macOS Apple Silicon**, and **macOS Intel**. It then publishes a GitHub Release with:
   - one `.zip` (Windows) or `.tar.gz` (Linux and macOS) per platform, containing the binary, `README.md`, and `how-to-use.md`
   - `SHA256SUMS.txt` with checksums
   - release notes generated from your commits

You can follow the build in the repository's **Actions** tab.

> The binaries aren't code-signed. Windows SmartScreen and macOS Gatekeeper will warn on first launch. [how-to-use.md](how-to-use.md) tells users how to get past these warnings.

---

## Troubleshooting (developers)

| Problem | Fix |
|---|---|
| `could not read ./api_key.txt` | You're running from a different folder. Run from the project root, or put `api_key.txt` next to the executable. |
| `401 Unauthorized` | The key is invalid or was revoked. Create a new one at https://console.groq.com/keys. |
| `429 Too Many Requests` | You hit the rate limit for your plan. Wait and retry. |
| A model you expected is missing | Groq only returns models your key can use. On Linux or macOS, check with `curl -s https://api.groq.com/openai/v1/models -H "Authorization: Bearer $(cat api_key.txt)"`. On PowerShell, use `Invoke-RestMethod` with `-Headers @{ Authorization = "Bearer $key" }`. |
| In PowerShell, `curl` errors about `IDictionary` | `curl` there is an alias for `Invoke-WebRequest`. Use `curl.exe` instead. |