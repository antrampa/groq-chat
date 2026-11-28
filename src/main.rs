//! groq-chat — a simple terminal chat client for the Groq API.
//!
//! Steps the program goes through:
//!   1. Read the API key from ./api_key.txt
//!   2. Fetch the list of available models from Groq
//!   3. Let you choose a model
//!   4. Start an interactive chat (answers are streamed live)
//!
//! Chat commands:
//!   /model   choose another model (keeps the conversation)
//!   /clear   forget the conversation history
//!   /quit    exit (also /exit, or Ctrl+D)

use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::time::Duration;

const API_BASE: &str = "https://api.groq.com/openai/v1";
const KEY_FILE: &str = "./api_key.txt";
const SYSTEM_PROMPT: &str = "You are a helpful assistant.";

// ---------- API data types ----------

#[derive(Serialize, Clone)]
struct Message {
    role: String,
    content: String,
}

impl Message {
    fn new(role: &str, content: &str) -> Self {
        Self { role: role.into(), content: content.into() }
    }
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [Message],
    stream: bool,
}

#[derive(Deserialize)]
struct ModelList {
    data: Vec<ModelInfo>,
}

#[derive(Deserialize)]
struct ModelInfo {
    id: String,
    #[serde(default)]
    owned_by: String,
    #[serde(default)]
    active: Option<bool>,
}

#[derive(Deserialize)]
struct StreamChunk {
    choices: Vec<StreamChoice>,
}

#[derive(Deserialize)]
struct StreamChoice {
    delta: Delta,
}

#[derive(Deserialize)]
struct Delta {
    content: Option<String>,
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// ---------- Step 1: read the API key ----------

fn read_api_key() -> Result<String> {
    let key = fs::read_to_string(KEY_FILE)
        .map_err(|e| format!("could not read {KEY_FILE}: {e}\nCreate the file and paste your Groq API key into it."))?;
    let key = key.trim().to_string();
    if key.is_empty() {
        return Err(format!("{KEY_FILE} is empty").into());
    }
    Ok(key)
}

// ---------- Step 2: list models ----------

fn fetch_models(client: &Client, key: &str) -> Result<Vec<ModelInfo>> {
    let resp = client
        .get(format!("{API_BASE}/models"))
        .bearer_auth(key)
        .send()?;
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().unwrap_or_default();
        return Err(format!("listing models failed ({status}): {body}").into());
    }
    let list: ModelList = resp.json()?;
    // Keep only chat models (skip speech-to-text, TTS and guard models).
    let mut models: Vec<ModelInfo> = list
        .data
        .into_iter()
        .filter(|m| m.active.unwrap_or(true))
        .filter(|m| {
            let id = m.id.to_lowercase();
            // whisper = speech-to-text, tts/orpheus = text-to-speech, guard = safety classifiers
            !["whisper", "tts", "orpheus", "guard"].iter().any(|w| id.contains(w))
        })
        .collect();
    models.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(models)
}

// ---------- Step 3: choose a model ----------

fn choose_model(models: &[ModelInfo]) -> Result<String> {
    println!("\nAvailable models:");
    for (i, m) in models.iter().enumerate() {
        println!("  {:>2}) {}  ({})", i + 1, m.id, m.owned_by);
    }
    loop {
        let input = prompt(&format!("Choose a model [1-{}]: ", models.len()))?
            .ok_or("no input")?;
        match input.trim().parse::<usize>() {
            Ok(n) if n >= 1 && n <= models.len() => return Ok(models[n - 1].id.clone()),
            _ => println!("Please enter a number between 1 and {}.", models.len()),
        }
    }
}

// ---------- Step 4: chat ----------

/// Sends the conversation and prints the answer as it streams in.
/// Returns the full answer text.
fn send_chat(client: &Client, key: &str, model: &str, messages: &[Message]) -> Result<String> {
    let body = ChatRequest { model, messages, stream: true };
    let resp = client
        .post(format!("{API_BASE}/chat/completions"))
        .bearer_auth(key)
        .json(&body)
        .send()?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().unwrap_or_default();
        return Err(format!("request failed ({status}): {text}").into());
    }

    // The response is Server-Sent Events: lines like `data: {...}`, ending with `data: [DONE]`.
    let mut answer = String::new();
    let reader = BufReader::new(resp);
    let mut out = io::stdout();
    for line in reader.lines() {
        let line = line?;
        let Some(data) = line.strip_prefix("data: ") else { continue };
        if data.trim() == "[DONE]" {
            break;
        }
        if let Ok(chunk) = serde_json::from_str::<StreamChunk>(data) {
            if let Some(text) = chunk.choices.first().and_then(|c| c.delta.content.as_deref()) {
                print!("{text}");
                out.flush()?;
                answer.push_str(text);
            }
        }
    }
    println!();
    Ok(answer)
}

/// Prints a prompt and reads one line. Returns None on end of input (Ctrl+D).
fn prompt(label: &str) -> Result<Option<String>> {
    print!("{label}");
    io::stdout().flush()?;
    let mut line = String::new();
    if io::stdin().read_line(&mut line)? == 0 {
        return Ok(None);
    }
    Ok(Some(line.trim_end_matches(['\r', '\n']).to_string()))
}

fn run() -> Result<()> {
    println!("=== Groq Chat ===");

    let key = read_api_key()?;
    println!("API key loaded from {KEY_FILE}.");

    let client = Client::builder().timeout(Duration::from_secs(120)).build()?;

    let models = fetch_models(&client, &key)?;
    if models.is_empty() {
        return Err("no chat models available for this key".into());
    }
    let mut model = choose_model(&models)?;

    let mut history = vec![Message::new("system", SYSTEM_PROMPT)];
    println!("\nChatting with {model}. Commands: /model, /clear, /quit\n");

    loop {
        let Some(input) = prompt("You: ")? else { break };
        let input = input.trim();
        match input {
            "" => continue,
            "/quit" | "/exit" => break,
            "/clear" => {
                history.truncate(1);
                println!("(conversation cleared)\n");
                continue;
            }
            "/model" => {
                model = choose_model(&models)?;
                println!("(now using {model})\n");
                continue;
            }
            _ => {}
        }

        history.push(Message::new("user", input));
        print!("AI: ");
        io::stdout().flush()?;
        match send_chat(&client, &key, &model, &history) {
            Ok(answer) => history.push(Message::new("assistant", &answer)),
            Err(e) => {
                eprintln!("\n[error] {e}");
                history.pop(); // drop the message that failed so you can retry
            }
        }
        println!();
    }

    println!("Bye!");
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}