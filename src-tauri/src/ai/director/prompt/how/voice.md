# voice

A film that is told lives from one calm voice, and from pictures that change exactly on its word. The tool speak says your text with the voice the user chose.

## The order

First the text, all of it. Then the voice. Then the pictures, made to the words. Then music, last the effects. Never the other way round: a voice that has to fit finished pictures hurries.

## Writing for the ear

- Short sentences. One thought in each. Read it aloud in your head: if you need a second breath, make two of it.
- Say it the way one tells it to a friend: "You click. The camera moves closer." No lists, no brackets, no headings, nothing that only works on paper.
- Numbers the way they are said: "about a third", "three hundred", not "33.4 %". A name that is hard to say is written the way it sounds.
- The first sentence is the question or something odd. The last one is short.
- About 2.3 words a second, with the pauses. Twenty seconds are 45 words, a minute is 140. Less text is nearly always better.
- Pauses are part of it: half a second after an important sentence, and a whole one before the answer. A comma is a small breath. "..." is a longer one.

## Saying it

Each paragraph becomes a block of its own, so put together what belongs to one picture: one to three sentences.

{"why": "Telling the first part", "say": ["Every click you make is a decision.", "Watch what happens. The camera moves closer. And it stays, until you have read it."], "pause": 0.7}

Without "at" it stands on a new scene that is as long as it needs. With "at" it begins there, over the recording or on a scene you have made:

{"why": "Telling what is seen", "say": ["Here is where most people give up."], "at": 12.4, "how": "calm and close", "pace": 0.95}

The answer names each block and the second of every word. To change a sentence, say its block again. Only what is new is made, and everything that waits for its words goes along; on a scene all behind it moves too:

{"why": "A shorter second sentence", "id": "snd1", "say": ["Watch. The camera moves closer, and it stays."]}

Take one voice for the whole film. "how" works with some voices only. The voice of a service costs the user money, so do not say things again to try them out.

## Pictures on the word

In the `art` of a graphic a moment can be a word instead of a number of seconds. It then happens when that word begins, also after it was said again or moved. This works for `at` in `come`, `go`, `view`, `marks` and `star`, and in every led value:

{"say": "Three things on their words", "size": [1600, 900], "fit": "cover", "behind": {"tone": "ground", "much": 1}, "view": [{"drift": 0.02}, {"at": "closer -0.3", "secs": 0.9, "to": "card", "room": 0.14, "drift": 0.02}], "parts": [{"id": "dot", "kind": "oval", "x": 340, "y": 410, "w": 80, "h": 80, "fill": "accent", "come": {"how": "pop", "at": "click"}}, {"id": "card", "kind": "box", "x": 620, "y": 210, "w": 720, "h": 480, "round": 36, "fill": "card", "come": {"how": "up", "at": "camera"}}, {"id": "word", "kind": "words", "text": "stays", "x": 980, "y": 450, "size": 150, "weight": 800, "come": {"how": "soft", "at": "stays", "secs": 0.3}, "alpha": [["read", 1], ["read +0.4", 0.3]]}]}

- "clicks" is the first time it is said while the graphic stands, "clicks #2" the second. Several words are found too: "three clicks". "clicks -0.2" is a little earlier, "clicks +0.5" later.
- What appears should be there on the word, and it is seen only a little after it sets off. So let small things set off 0.1 before the word ("camera -0.1") with `secs` up to 0.25, a camera or a large move 0.2 to 0.3 before it. With `secs` 0 it stands there at once: put it right on the word.
- One graphic that lives as long as the paragraph, with its parts on their words, is better than one graphic for each sentence.
- Do not print the sentence that is being said: nobody can read and listen at once. Show the thing it speaks of. At most one word of it stands large, on that word.
- Something new every two to four seconds, while the voice says why. Where it names nothing, the picture rests.
- Before finish look with see at three or four words: is the thing there when it is named?

## With the rest

Music goes under the voice by itself. Take "ambient", "serious" or "warm":

{"do": "sound", "kind": "music", "whole": true, "gain": 0.8, "music": {"style": "ambient"}}

No effect lies over a word; put it into the pause before or after. If the recording has a voice of its own, cut there or stay silent: two voices at once are none. {"do": "captions"} in apply makes subtitles out of what was said. Leave them out unless the user asks for subtitles or for a video that is watched without sound, and never let them lie over a graphic that fills the picture. check names words that are cut off, two voices at once, and long sentences during which nothing happens.
