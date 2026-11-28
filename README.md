# groq-chat

A small terminal chat client for the Groq API, written in Rust.

## Step by step

### 1. Install Rust
If you don't have it yet, install it from https://rustup.rs and check that it works:
```
cargo --version
```

### 2. Create the project
```
cargo new groq-chat
cd groq-chat
```

### 3. Add your API key
1. Get a key at https://console.groq.com/keys
2. Create a file called `api_key.txt` in the project folder (the same folder as `Cargo.toml`) and paste the key into it, with nothing else on the line.

```
groq-chat/
├── Cargo.toml
├── api_key.txt     <- your key goes here
└── src/
    └── main.rs
```

> The program looks for `./api_key.txt` in the folder you **run it from**.
> If you use git, add `api_key.txt` to `.gitignore` so you never commit your key.

### 4. Run it
```
cargo run --release
```

### 5. Choose a model and chat
```
=== Groq Chat ===
API key loaded from ./api_key.txt.

Available models:
   1) llama-3.1-8b-instant  (Meta)
   2) llama-3.3-70b-versatile  (Meta)
   ...
Choose a model [1-8]: 2

Chatting with llama-3.3-70b-versatile. Commands: /model, /clear, /quit

You: Hello!
AI: Hi! How can I help you today?
```
The model list comes from Groq at startup, so it always matches what your key can use.

## Chat commands
| Command  | What it does                                      |
|----------|---------------------------------------------------|
| `/model` | pick a different model (the conversation is kept)  |
| `/clear` | forget the conversation history                    |
| `/quit`  | exit (`/exit` or Ctrl+D also work)                 |

## How it works
- **`read_api_key`** reads and trims `./api_key.txt`.
- **`fetch_models`** calls `GET /openai/v1/models` and keeps only the chat models (it skips speech and guard models).
- **`choose_model`** shows a numbered menu.
- **`send_chat`** sends the whole conversation to `POST /openai/v1/chat/completions` with `stream: true` and prints the reply as it arrives, so the model remembers earlier messages.

To change the assistant's behaviour, edit `SYSTEM_PROMPT` at the top of `main.rs`.

## Building a standalone executable
```
cargo build --release
```
The program ends up at `target/release/groq-chat` (`groq-chat.exe` on Windows). Run it from a folder that contains `api_key.txt`.