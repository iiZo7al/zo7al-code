<div align="center">

# Zo7al Code

**تطبيق برمجة بالذكاء الاصطناعي، عربي من أول يوم** · An AI coding app made Arabic-first

[تحميل آخر إصدار · Download the latest release](../../releases/latest)

</div>

---

## بالعربي

افتح مجلد مشروعك واكتب وش تبغى، وهو يقرأ ويعدّل ويشغّل ويصلّح. الواجهة عربية كاملة من اليمين لليسار، وبالإنجليزي كمان.

- **حسابك أو مفتاحك**: دخول ChatGPT وCodex وGoogle AI وGitHub Copilot، أو مفاتيح API لـ Claude وGemini وDeepSeek وOpenAI وOpenRouter وغيرها، وOllama على جهازك
- **Claude Code** يتثبت بزر من داخل التطبيق، وتستخدمه بحسابك
- **أنت المتحكم**: خطة، اسألني، قبول التعديلات، أو تلقائي
- **رجّع كل شيء**: تشوف كل تعديل بالأخضر والأحمر، وترجّعه بضغطة، حتى لو مشروعك بدون Git
- **كل شيء بجنب المحادثة**: الملفات ومحرر، ومعاينة الموقع، والتيرمنال، وGit
- **أكثر من محادثة مع بعض**، كل وحدة على نسخة لحالها، أو نفس الطلب لأكثر من نموذج وتختار الأفضل
- **مهارات وMCP وإضافات ومهام مجدولة**، ومكتبتك ومشاريعك وبحث في محادثاتك
- **من جوالك**: تطبيق أندرويد وآيفون يتحكم في التطبيق اللي على كمبيوترك من أي مكان، والرسائل مشفّرة بينهم
- **ثيم على ذوقك**: اكتب `/theme` ووصف الشكل، والذكاء الاصطناعي يصممه

### التثبيت
نزّل ملف جهازك من [الإصدارات](../../releases/latest):

| جهازك | الملف | يحتاج |
|---|---|---|
| ويندوز | `Zo7al-Code-Setup-x.x.x.exe` | Windows 10 أو أحدث، 64-bit |
| ماك بشريحة M | `Zo7al-Code-Mac-Apple-Silicon-x.x.x.zip` | macOS 11 أو أحدث |
| ماك Intel | `Zo7al-Code-Mac-Intel-x.x.x.zip` | macOS 11 أو أحدث |
| لينكس | `Zo7al-Code-Linux-x.x.x.AppImage` أو `.deb` | 64-bit |
| أندرويد (ريموت) | `Zo7al-Code-Android-x.x.x.apk` | Android 9 أو أحدث |
| آيفون وآيباد (ريموت) | `Zo7al-Code-iPhone-x.x.x.ipa` | iOS 16 أو أحدث، وتوقّعه بحساب Apple حقك |

الماك يمنعه أول مرة: روح System Settings ثم Privacy & Security واضغط Open Anyway. وتطبيق الجوال يحتاج التطبيق مفتوح على كمبيوترك.

نسخ الماك والآيفون ما انجربت على جهاز حقيقي للحين.

التطبيق مجاني، بس استخدام النماذج على حسابك أو مفتاحك عند كل شركة.

### البناء من الكود
التطبيق مفتوح المصدر برخصة [MIT](LICENSE). على ويندوز تحتاج [Node.js](https://nodejs.org) 22.15 أو أحدث، و[Rust](https://rustup.rs)، وأدوات C++ من Visual Studio:

```powershell
git clone https://github.com/iiZo7al/zo7al-code.git
cd zo7al-code
npm ci
npm ci --prefix engine
npx tauri dev
```

- ملف التثبيت: `npm run setup`
- الاختبارات: `npm run check` و`npm test`، و`cargo test --lib` داخل `src-tauri`
- سكربتات ماك ولينكس في `desktop/`، والجوال في `phone/`، وفيها مسارات جهازي فعدّلها على جهازك
- إذا بتنشر نسختك، غيّر `RELAY` في `src-tauri/src/remote.rs` لخادمك، ورابط التحديث ومفتاحه في `src-tauri/tauri.conf.json`

---

## English

Open your project folder and say what you want; it reads, edits, runs and fixes. The interface is fully Arabic (right-to-left), and English too.

- **Your account or your key**: sign in with ChatGPT, Codex, Google AI and GitHub Copilot, or use API keys for Claude, Gemini, DeepSeek, OpenAI, OpenRouter and more, and Ollama on your PC
- **Claude Code** installs with a button inside the app, and runs with your own account
- **You stay in control**: plan, ask me, accept edits, or auto
- **Undo everything**: see each change in green and red and take it back with a click, even without Git
- **Everything beside the chat**: files and an editor, site preview, terminal and Git
- **Several chats at once**, each in its own copy, or one request to several models and keep the best
- **Skills, MCP, plugins and scheduled tasks**, plus your library, projects and chat search
- **From your phone**: an Android and iPhone app steers the one on your computer from anywhere, with messages encrypted between them
- **A theme to your taste**: type `/theme` and describe the look, and the AI designs it

### Install
Get the file for your device from [Releases](../../releases/latest):

| Device | File | Needs |
|---|---|---|
| Windows | `Zo7al-Code-Setup-x.x.x.exe` | 64-bit Windows 10 or newer |
| Mac with an M chip | `Zo7al-Code-Mac-Apple-Silicon-x.x.x.zip` | macOS 11 or newer |
| Intel Mac | `Zo7al-Code-Mac-Intel-x.x.x.zip` | macOS 11 or newer |
| Linux | `Zo7al-Code-Linux-x.x.x.AppImage` or `.deb` | 64-bit |
| Android (remote) | `Zo7al-Code-Android-x.x.x.apk` | Android 9 or newer |
| iPhone and iPad (remote) | `Zo7al-Code-iPhone-x.x.x.ipa` | iOS 16 or newer, signed with your own Apple account |

macOS blocks it the first time: open System Settings, then Privacy & Security, and press Open Anyway. The phone app needs the app open on your computer.

The Mac and iPhone builds have not been tried on a real device yet.

The app is free; the models run on your own account or key with each company.

### Build from source
The app is open source under the [MIT](LICENSE) licence. On Windows you need [Node.js](https://nodejs.org) 22.15 or newer, [Rust](https://rustup.rs) and the Visual Studio C++ build tools:

```powershell
git clone https://github.com/iiZo7al/zo7al-code.git
cd zo7al-code
npm ci
npm ci --prefix engine
npx tauri dev
```

- The setup file: `npm run setup`
- Tests: `npm run check` and `npm test`, and `cargo test --lib` inside `src-tauri`
- The Mac and Linux scripts are in `desktop/` and the phone app is in `phone/`; they hold paths from my PC, so change those to yours
- If you publish your own version, point `RELAY` in `src-tauri/src/remote.rs` at your own server, and change the update address and key in `src-tauri/tauri.conf.json`

---

<sub>Code: MIT, and the parts by others are listed in [LICENSES.txt](LICENSES.txt). Runs on the open-source OpenCode engine (MIT). Not made by, affiliated with or endorsed by OpenCode, OpenAI, Anthropic, Google, GitHub or any other company named here. Names and logos belong to their owners.</sub>
