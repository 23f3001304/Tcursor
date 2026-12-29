# Changelog

What changed in each TCursor release, newest first. The Release workflow copies the section of the
tagged version into the GitHub release (`tools/ci/release-notes.mjs`) and refuses to build a release
whose version has no section here, so this file is where "what changed" gets written: in the same
pull request as the change, or at the latest before tagging. A release candidate (`v0.1.0-rc.1`)
uses the section of the version it is a candidate for. A version that was never released by itself says so
in its heading, `(released with <version>)`, and its section goes into that release too.

## 0.4.0

Effects for one thing in the picture, all AI models on one page of the settings, and graphics that were drawn again from the ground up.

### AI models

- A new page in the settings, "AI models", lists everything that can be downloaded: finding people and things, captions, pictures, voices, 3D models, and the eyes for demos. All of it is optional, and TCursor works without it.
- Each one shows its size, whether it is there, how far a download is, and why one failed. You can stop it and go on later, or remove it. Downloads come one after the other and go on when you close the settings.
- The page shows what is free on the disk and on the graphics card, and says when your card is smaller than a model was made for. All models can be moved to another folder or drive.
- The settings have pages: General, AI that edits, Pictures and voices, AI models.

### Effects for one thing

- Point at a person, a window, a card or anything else in the recording and give an effect only to that, or only to what is around it. TCursor follows its shape through the video.
- The AI can find things by name and aim effects at them. The models for it run on your computer.

### Graphics

- The ready-made graphics, infographics and 3D scenes were drawn again: larger type, real light and material, true proportions, and marks that travel from one question to the next.
- Tables, beats and new kinds of charts for graphics you or the AI draw.
- The AI designs its films as drawings that show how a thing works, not as a row of photos.
- A library of 173 infographic forms, 42 layouts, 28 treatments and 29 movements. The AI looks up what fits the content and mixes one of each kind; 30 of the forms are ready to use in the editor under "Forms".
- The AI can render shots in Blender with materials, light and a camera made for it: metal, wood, leather, paper, knitting and wool, things that move with weight, and signs with real letters. TCursor asks you before such a script runs.
- Before it draws a film, the AI writes down its story in five lines: who it is about, what they want, what is in the way, where it turns, and how it ends. The sketch then says where one scene only follows another without a reason.

### Fixed

- When the edits of a project cannot be read, TCursor says so and shows where the old file is, instead of opening an empty timeline without a word.
- Moving shapes and photos blur without lines in them.
- Free graphics memory is read correctly when Windows lists the same card twice.
- A cut in a 3D body no longer flashes or leaps, and glow and soft edges keep to what can be seen.

## 0.3.0 (released with 0.4.0)

The AI makes whole films: launch films, explainers and essays, from a recording or from one sentence. With graphics, 3D scenes, pictures, voices, music and sound.

### Films by the AI

- Ask for a film without having recorded anything. The AI thinks of an idea, draws a sketch of the main frames and of how each one turns into the next, and only then makes the film. You see the sketch while it works and beside its plan.
- It makes pictures, 3D models and voices on your own graphics card, or with your own key at a service. Nothing is fetched before you say yes to the size.
- It looks at how much memory of the graphics card is free before it uses it, takes only what fits, and always leaves some for your other programs. When it gets tight it paints smaller, works on the processor, or says what it needs. The settings show what is free.
- Music that is written to fit the length and the cuts of the video, and sound effects.
- It can film a website for you: it looks at the page with a vision model that runs on your computer, rehearses the steps and records them. It asks before it sends or changes anything.
- It can work in Blender and After Effects and bring the result into your video. You see each script before it runs.
- It checks its own work: flashing pictures, words that nobody can read in time, empty moments, frames that look alike.

### Graphics

- A new page with more than 100 ready-made graphics in 16 styles: charts and big numbers, infographics that move from one question to the next, timelines and steps, pieces of an interface that type and switch by themselves, photos that come apart in layers, pages for essays, and 3D scenes. Change the words, the table, the colours, and every layer in them.
- A thing can travel from one graphic into the next: a photo becomes a dot in a chart, one dot becomes ten, and a picture can grow out of the recording and become it again.
- Graphics can be mixed: a whole graphic can lie in another one, such as a chart and a seal beside a photo. Its words and its table are changed in the same place.
- Words can run around a circle, and 35 photos and cut-out things are there to be used.
- Your own files: add or drop in characters, logos, photos, GIFs, clips, SVG drawings and 3D models (glb, gltf, obj). You and the AI can use them in every video, and a 3D character can play its own movements.
- The AI can draw graphics itself, part by part, from shapes, icons, words and tables, flat or in a room with light and a camera.

### Text and effects

- 98 new looks: dither, dots, print, old screens, paper, paint, light, and cuts out of grids, blocks and letters.
- 86 new text effects: chat bubbles, a prompt box, stickers, ink, thread, smoke, a heat camera, words that react to your pointer, words around the window and more. Texts can have shapes that go with the words, such as bubbles, ticks, frames and arrows.
- Moving, sizing or turning the frame of a text now moves everything that belongs to it.
- The ground behind a text can be taken away, and the words have an opacity.
- Brightness for every layer: the background, the window, the webcam, texts and graphics. The picture behind a text can be dimmed and blurred.
- All effects stand on one page. Before, tabs hid most of them.

### Recorder

- Starting a recording is one smooth movement: the card becomes the pill without shaking, and Record turns into Stop.
- The recorder shows the chosen screen or window live.
- The taskbar icon moves, and rests during a recording. You can turn this off in the General settings.

### Setup

- The setup knows what is on your computer. It offers to update, open, repair or uninstall TCursor, and tells you both versions.
- TCursor has its own uninstaller. Your recordings always stay, and you choose whether your settings go too.
- If TCursor is open during an update, it is asked to close and can save its recording first.
- An update no longer leaves files of the old version behind, and a shortcut you deleted stays deleted.
- Projects have their own icon, and Windows shows new icons right after an update.

### Fixed

- A file dropped onto the window no longer opens in place of TCursor.
- What the AI sets for the brightness of the window and the webcam is kept.
- Captions are easier to read: the box is stronger by default, and the word being spoken stands out from it in every theme colour.
- While a part of the window is raised, the pointer stays with the window behind it. Before, it was drawn once more on top.

## 0.2.0

A new editor, a much larger set of effects, and an AI that can edit a whole video when you ask for one.

### Editor

- The editor was rebuilt. The tools stay on the left, the settings of whatever you pick open on the right, and one field, `Ctrl K`, finds any tool or setting. The recorder window and the setup were redrawn as well, around a new logo.
- A recording opens on a clean timeline. "Zoom where I click" turns your clicks into zooms, each one a block you can move, stretch or delete. It looks at what is on the screen, so a zoom shows a whole dialog or card and does not cut through words.
- A block always stays one piece: where it overlaps another it moves to the next free row. Effects can be clicked or dragged onto the timeline.

### Effects and text

- Close to 200 effects with settings of their own: depth, light, 3D stages, click effects, transitions, callouts, charts and titles. They can be combined, and every card shows the effect on your own recording.
- You can make effects yourself. An effect is a set of formulas with its own sliders, and you can start from any of the ready-made ones.
- A free text tool with styles, movements and textures that can be mixed.
- All cursor sets were redrawn and come with animated busy pointers.

### AI

- Nothing is edited by AI until you ask. Then it reads the recording, plans the edit, looks at its own result and hands you a plan, and you keep or drop each change.
- Three ways to run it: Claude with your own API key, your own Claude app through MCP, or a model on your computer through Ollama. With Claude, pictures of the recording leave your computer, and TCursor asks you before the first time.

### Recording

- A single window can be recorded, and it can be moved or resized during the take: the pointer, the clicks and the zooms stay on the same spot of the picture.
- A recording survives a crash or a power cut. It is saved while it runs, and the next time TCursor starts it offers the recording, complete up to about the last two seconds.
- When other programs already use all hardware encoders, the processor takes over.

### Export and preview

- The export is faster: about 340 pictures a second at 1080p and 125 at 4K on the development machine. A running export can be cancelled.
- Colours, cursor, zooms and masks look the same in the preview and in the export.

### Fixed

- Blur and pixelate now cover the recording itself, at full strength for their whole time. Before, blurred text could stay readable, and a zoom or a fade could show what was meant to be hidden.

## 0.1.0

The first public release, so everything below is new.

### Recording

- Records a display together with the webcam, the microphone and the system audio, each of which can be switched off. Pause and resume are exact: paused time is removed from the video, the audio and the recorded input alike.
- The camera, the microphone and the recorded display can be switched in the middle of a take. The segments are joined when the take stops.
- Frames are encoded on the GPU through Media Foundation, with FFmpeg as the compatibility encoder. Every frame keeps its own capture time, so the export stays in sync with the audio even when the capture rate varies.
- While a take runs the HUD shrinks to one small pill (webcam, timer, level meter, Pause, Stop) that is kept out of the capture.

### Auto-zoom and cursor

- The camera zooms in on clicks and typing by itself and follows the cursor while zoomed, and a hotkey holds a manual zoom. Every automatic zoom becomes an editable region on the timeline.
- The cursor is redrawn rather than recorded: smoothed along its path, tilted slightly in the direction it moves, and drawn from one of 16 bundled cursor packs or a pack you import.
- Click effects, and a cursor spotlight with six looks: classic, blur, halo, breathing, nebula and vignette.

### Editor

- A timeline with lanes for zooms, effects, layouts, camera moves, text, captions, clips and audio, an inspector for whatever is selected, and undo and redo for every edit.
- Trim, cuts and speed changes share one time map, so the picture, the audio and every effect stay aligned. "Remove silences" cuts the quiet stretches in one step.
- Clips: split at the playhead (B), reorder, trim an edge, and dissolve from one clip into the next.
- Layouts arrange the screen and the webcam. Panels can be dragged on the stage with smart guides, and the webcam can move, resize and change shape over time with keyframes.
- Masks that blur, pixelate or highlight a rectangle, a colour grade picked from a table of presets, and animated text in four kinds: title, lower third, big stat and callout.
- Backgrounds from the bundled wallpapers and gradients or from your own image, and the usual aspect ratios, vertical included.
- A paused preview frame is rendered by the export's own renderer, so what you line up in the editor is what the export draws.

### Captions and AI director

- Captions are transcribed on your machine by whisper.cpp, on the GPU through Vulkan (NVIDIA, AMD and Intel from the same build). The speech model is downloaded the first time you ask for captions. Captions can be edited and are drawn into the export.
- The AI director looks at frames of the recording with a local model served by Ollama and proposes an edit plan, which you review before anything is applied.

### Export and projects

- A GPU compositor renders the export and a hardware encoder writes it where there is one, with a dialog for format, resolution, frame rate and quality.
- A recording is a folder with a `.tcursor` project file that opens in the editor on a double click.

### Install and privacy

- Three installers, built from the tagged commit on a clean GitHub runner and listed with their SHA-256 checksums: the branded `TCursorSetup.exe`, a plain NSIS installer and an MSI. They are not code-signed yet.
- No account, no telemetry and no update check. The only network use is the speech model download and the local Ollama server, both started by you.
