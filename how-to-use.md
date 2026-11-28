# How to use Groq Chat

Groq Chat lets you chat with AI models from Groq, right in a terminal window.
You don't need to install anything else or know how to program. It takes about 5 minutes to set up.

---

## Step 1: Download the program

1. Go to the **Releases** page of this project on GitHub (on the right side of the project page).
2. Under the newest version, open **Assets** and download the file for your computer:

| Your computer | File to download |
|---|---|
| Windows | `groq-chat-...-windows-x86_64.zip` |
| Mac with Apple chip (M1, M2, M3, M4) | `groq-chat-...-macos-arm64.tar.gz` |
| Mac with Intel chip | `groq-chat-...-macos-x86_64.tar.gz` |
| Linux / Ubuntu | `groq-chat-...-linux-x86_64.tar.gz` |

> **Not sure which Mac you have?** Click the Apple menu  → **About This Mac**.
> If it says "Chip: Apple M…", pick **arm64**. If it says "Processor: Intel…", pick **x86_64**.

3. Unpack the file into a folder you can find easily, like `Documents\groq-chat`.
   - **Windows:** right-click the zip → **Extract All…**
   - **Mac:** double-click the `.tar.gz` file.
   - **Linux:** right-click → **Extract Here**, or run `tar -xzf groq-chat-*.tar.gz`

---

## Step 2: Get your free Groq API key

The API key is like a password that lets the program use Groq on your behalf.

1. Go to **https://console.groq.com** and sign up. You can sign in with Google, GitHub, or an email address.
2. In the menu, click **API Keys** (or go straight to https://console.groq.com/keys).
3. Click **Create API Key**, give it any name (for example "groq-chat"), and confirm.
4. **Copy the key right away.** It starts with `gsk_`, and Groq shows it only once.
   If you lose it, just delete it and create a new one.

> 🔒 **Keep your key private.** Don't share it, post it online, or send it in screenshots.
> Anyone with your key can use your Groq account.

Groq's free plan has usage limits. If you chat a lot, you may sometimes have to wait a minute before you can send more messages.

---

## Step 3: Save the key in a file called `api_key.txt`

The program looks for a file named **`api_key.txt`** in **the same folder as the program**.

### Windows
1. Open the folder where you extracted Groq Chat.
2. Right-click an empty space → **New** → **Text Document**.
3. Name it `api_key` (Windows adds `.txt` by itself).
4. Open it, paste your key, then save and close the file.

> ⚠️ **Watch out for `api_key.txt.txt`.** If Windows hides file extensions, typing `api_key.txt` ends up as `api_key.txt.txt`.
> To check, in File Explorer click **View** → **Show** → **File name extensions**.

### Mac
1. Open **TextEdit**, then choose **Format** → **Make Plain Text**.
2. Paste your key.
3. Save it as `api_key.txt` in the Groq Chat folder. If TextEdit asks, choose **Use .txt**.

### Linux
Open a terminal in the Groq Chat folder and run this (replace the example with your real key):
```
echo "gsk_your_key_here" > api_key.txt
```

The file should contain **only the key**, with nothing else.

Your folder should now look like this:
```
groq-chat/
├── groq-chat        (groq-chat.exe on Windows)
├── api_key.txt
├── README.md
└── how-to-use.md
```

---

## Step 4: Start the program

### Windows
Double-click **`groq-chat.exe`**.

The first time, Windows may show **"Windows protected your PC"**. That's because the program isn't signed by a publisher, not because something is wrong.
Click **More info** → **Run anyway**.

### Mac
On a Mac, start it from the Terminal (double-clicking won't find your key file):

1. Open **Terminal** (press ⌘ + Space and type "Terminal").
2. Type `cd ` (with a space after it), drag the Groq Chat folder into the Terminal window, and press **Enter**.
3. The first time only, run this so macOS lets the program open:
   ```
   xattr -d com.apple.quarantine groq-chat
   chmod +x groq-chat
   ```
4. Start it:
   ```
   ./groq-chat
   ```

### Linux / Ubuntu
Open a terminal in the Groq Chat folder and run:
```
chmod +x groq-chat
./groq-chat
```
(You only need the `chmod` line the first time.)

---

## Step 5: Pick a model and chat

You'll see a list of models like this:
```
Available models:
   1) allam-2-7b  (SDAIA)
   2) openai/gpt-oss-120b  (OpenAI)
   3) openai/gpt-oss-20b  (OpenAI)
   4) qwen/qwen3.8-27b  (Alibaba Cloud)
Choose a model [1-4]:
```
Type a number and press **Enter**. Then type your message after `You:` and press **Enter**. The answer shows up word by word.

**Which model should I pick?**
- **openai/gpt-oss-120b**: the smartest one. A good default for most questions.
- **openai/gpt-oss-20b**: faster, good for quick and simple questions.
- **qwen/qwen3.8-27b**: another strong general-purpose model.
- **allam-2-7b**: a small model made mainly for Arabic and English.

The list comes directly from Groq, so it may look different for you.

### Commands you can type while chatting
| Type this | What it does |
|---|---|
| `/model` | Switch to another model (the chat continues) |
| `/clear` | Start a fresh conversation |
| `/quit` | Close the program |

---

## Something went wrong?

| What you see | What to do |
|---|---|
| `could not read ./api_key.txt` | The file is missing, has the wrong name, or is in another folder. Check Step 3, including the `.txt.txt` warning. |
| `api_key.txt is empty` | Open the file and paste your key, then save it. |
| `401` or `Invalid API Key` | The key is wrong or was deleted. Create a new key at https://console.groq.com/keys and paste it into the file. |
| `429` or `rate limit` | You hit Groq's usage limit. Wait a minute and try again. |
| `error sending request` | Check your internet connection. A firewall or VPN may also be blocking it. |
| Mac says the app "can't be opened" or "is damaged" | Run the `xattr` command from Step 4. |
| Windows: the window flashes and closes | Make sure `api_key.txt` is next to `groq-chat.exe`. The program shows the error and waits for you to press Enter. |