# The ad

1. `npx tauri build --debug --no-bundle`, then `node ad/capture.mjs <folder>` films the real app in both languages. The model's answers are scripted, everything else is real.
2. The Remotion project is built in `C:/zcode-build/ad` (`npm install`, fonts and logos in its `public`, `pictures.mjs <folder's parent>` copies the film's frames there). `picture()` in `src/Ad.tsx` names frames of that film: after filming again, set its numbers again.
3. `render.sh` makes the sound (`sound.mjs`, all of it generated) and the four videos.
