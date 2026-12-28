# src-tauri/src/shoot/page/mod.rs

The page in TCursor's browser. Three small scripts run in it before its own:

- `clock.js` replaces its clocks (`Date`, `performance.now`, timers, `requestAnimationFrame`) and moves CSS movements by hand, so that `__clock.step(ms)` is all the time that passes. Soft scrolling is done here as well, because the browser would do it on its own time. Links and new windows stay in the one page. Each step says whether the picture may have changed and whether something is still under way.
- `tree.js` says what is there: `__tree.all()` lists what can be seen with its name, kind and box, `under` says what is on top at a point, `one` and `over` ask about a thing by its number, `focus` says what has the keys, `scroller` finds the box a thing is scrolled in, `words` gives the first words. It looks into shadow roots, not into pages of other sites.
- `tidy.js` presses the most private answer to a cookie question, in several languages, or hides the question. It never agrees. It hides chat bubbles, scroll bars and focus rings, and lets the line in a field blink on the held clock.
