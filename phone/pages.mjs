// The phone app shows the same page the computer serves, so there is only one of it. Runs before every phone build.
import { copyFileSync, mkdirSync } from 'node:fs';
const at = (f) => new URL(f, import.meta.url);
mkdirSync(at('ui/'), { recursive: true }); copyFileSync(at('../src-tauri/src/remote.html'), at('ui/index.html'));
