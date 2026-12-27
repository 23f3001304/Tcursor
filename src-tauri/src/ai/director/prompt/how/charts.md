# charts

A part of `kind` "chart" draws a chart into its box, `x`, `y`, `w`, `h`. Its `chart` says which one and which table. Where bars and points stand is worked out from the table, so never draw data by hand from boxes.

`chart`: `kind`; `data` the table's name; `columns` the names of the values of a row, for charts with several; `focus` the names of the rows it is about: they wear the accent and all others step back; `before` and `after` what stands around a number, such as "$" and "%"; `digits` after the point; `sort` true puts the largest first; `most` and `least` the ends of the scale; `numbers`, `names`, `grid` true or false; `mark` {"value": 33, "name": "Average"} a line across; `thick` 0 to 1 how much of its slot a bar takes, or how thick a ring is. The part's `size` is the size of its letters, 38 to 48 on a sheet of 1600.

The kinds, and what a row is:

- [name, value]: bars (lying, for long names and rankings), columns (standing, for few or for periods), lollipop (many similar values), funnel (each step a part of the one before).
- [name, value, value, ...] with `columns`: lines (each row a line, up to 4), stacked (each column a part), race (each column a period: the bars overtake each other, 6 to 12 s), slope (two columns: then and now), heat (a field for every number).
- area takes [period, value]: one line with a field under it.
- Parts of a whole, [name, value]: donut (up to 5, the focus stands in its middle), strip (one bar, needs little height), waffle (a hundred fields), people (one row, `most` 10: "7 out of 10"), gauge (one row, `most` its end).
- dots takes [name, across, up, how large], `columns` name the two directions.

Which one: comparing amounts is best done by length, so take bars or columns before anything round. Donut only for two to five parts that make up 100. Lines only for time. Never two scales in one chart: make two charts, one after the other. Bars begin at zero, always.

Movement: `come` {"how": "draw", "at": 0.4, "secs": 1.4} lets bars rise, lines draw themselves and numbers count. A race and a line may take longer. Afterwards the chart rests. To speak about one bar after another, set the focus in a second graphic that starts where the first one ends, with `come` {"how": "none"}.

Around the chart: the title that says the message at the top, one line under it for what is counted and in what, and the source at the bottom if there is one. The ready-made charts have all of that as the parts title, sub, chart and source.

{"like": "line", "say": "Views", "data": {"rows": [["This year", 12, 19, 34, 61], ["Last year", 10, 14, 15, 22]]}, "parts": {"title": {"text": "Views have tripled"}, "chart": {"chart": {"columns": ["Q1", "Q2", "Q3", "Q4"], "focus": ["This year"], "after": "k"}}}}
{"like": "donut", "say": "What people make", "data": {"rows": [["Lessons", 55], ["Demos", 30], ["Other", 15]]}, "parts": {"title": {"text": "More than half are lessons"}, "chart": {"chart": {"focus": ["Lessons"]}}}}
{"like": "columns", "say": "Load time", "data": {"rows": [["1.0", 4.2], ["1.5", 2.6], ["2.0", 0.8]]}, "parts": {"title": {"text": "Five times faster"}, "chart": {"chart": {"focus": ["2.0"], "after": " s", "digits": 1}}}}

One of your own, with a chart as one part among others:

{"say": "Storage", "size": [1600, 900], "behind": {"tone": "ground", "much": 1}, "data": {"use": [["of the disk is full", 73]]}, "parts": [{"id": "ring", "kind": "chart", "x": 0, "y": 100, "w": 760, "h": 700, "size": 46, "chart": {"kind": "gauge", "data": "use", "most": 100, "after": "%"}, "come": {"how": "draw", "secs": 1.4}}, {"id": "say", "kind": "words", "text": "Time to clean up", "x": 840, "y": 250, "w": 760, "h": 240, "size": 110, "weight": 780, "side": "left", "come": {"how": "up", "at": 0.6, "far": 40}}, {"id": "tip", "kind": "words", "text": "Old recordings take the most", "x": 840, "y": 510, "w": 700, "h": 120, "size": 46, "fill": "quiet", "side": "left", "come": {"how": "fade", "at": 1}}]}
