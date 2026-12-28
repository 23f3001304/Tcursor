# charts

A part of `kind` "chart" draws a chart into its box, `x`, `y`, `w`, `h`. Its `chart` says which one and which table. Where bars and points stand is worked out from the table, so never draw plain data by hand. When the picture has to turn into the next one, read "infographics" instead.

`chart`: `kind`; `data` the table's name; `columns` the names of the values of a row, for charts with several; `focus` the names of the rows it is about: they wear the accent and all others step back; `before` and `after` what stands around a number, such as "$" and "%"; `digits` after the point; `sort` true puts the largest first; `most` and `least` the ends of the scale; `numbers`, `names`, `grid` true or false; `mark` {"value": 33, "name": "Average"} a line across; `thick` 0 to 1 how much of its slot a bar takes, or how thick a ring is.

The kinds, and what a row is:

- [name, value]: bars (lying, for long names and rankings; each name over its bar when there is room), columns (standing, for few or for periods), lollipop (many similar values), funnel (each step a part of the one before).
- [name, value, value, ...] with `columns`: lines (each row a line, up to 4), stacked (each column a part), race (each column a period: the bars overtake each other, 6 to 12 s), slope (two columns: then and now), heat (a field for every number).
- area takes [period, value]: one line with a field under it.
- Parts of a whole, [name, value]: donut (up to 5, names around it, the focus stands in its middle), strip (one bar, needs little height), waffle (a hundred fields), people (one row, `most` 10: dots, "7 out of 10"), gauge (one row, `most` its end).
- dots takes [name, across, up, how large], `columns` name the two directions.

Which one: amounts are compared best by length, so take bars or columns before anything round. Donut only for two to five parts that make up 100. Lines only for time. Never two scales in one chart: make two charts, one after the other. Bars begin at zero, always.

How large: the chart takes 60 to 90 % of the picture. Its `size` is the size of its letters, 32 to 54 where the short side is 900; small print follows from it. No box around it, no list of colours beside it: names stand at the ends of lines and beside their parts already. The headline may lie over the low end of the data, where nothing is.

Movement: `come` {"how": "draw", "at": 0.4, "secs": 2.2} lets bars rise, lines draw themselves and numbers count. A race runs by itself. Afterwards it rests for 2 s: 5 to 7 s in all. To speak about one bar after another, set the focus in a second graphic that starts where the first one ends, with `come` {"how": "none"}.

The ready ones have the names of the kinds (bars, columns, line, area, donut, gauge, waffle, people, strip, funnel, race, slope, stacked, dots, heat). Each has the table rows and the parts title, chart and source, and fits any shape of picture. Give it your rows, a title that says the finding, and your source, or "source": null. Their own styles differ, so set the `style` of your film. `people` has a second table, million, a dot for each unit of what the share comes to, and a second headline, next: change both or take the two parts one and next away.

{"like": "line", "style": "graphite", "say": "Views", "data": {"rows": [["This year", 12, 19, 34, 61], ["Last year", 10, 14, 15, 22]]}, "parts": {"title": {"text": "Views have grown five times"}, "source": {"text": "Thousands of views in each quarter"}, "chart": {"chart": {"columns": ["Q1", "Q2", "Q3", "Q4"], "focus": ["This year"], "after": "k"}}}}
{"like": "donut", "say": "What people make", "data": {"rows": [["Lessons", 55], ["Demos", 30], ["Other", 15]]}, "parts": {"title": {"text": "More than half are lessons"}, "source": null, "chart": {"chart": {"focus": ["Lessons"]}}}}
{"like": "columns", "say": "Load time", "data": {"rows": [["1.0", 4.2], ["1.5", 2.6], ["2.0", 0.8]]}, "parts": {"title": {"text": "Five times faster"}, "source": {"text": "Seconds until the first page"}, "chart": {"chart": {"focus": ["2.0"], "after": " s", "digits": 1}}}}

One of your own, with a chart as one part among others:

{"say": "Storage", "style": "pine", "fit": "page", "behind": {"tone": "ground", "much": 1}, "view": [{"at": 0, "drift": 0.004}], "data": {"use": [["of the disk is full", 73]]}, "parts": [{"id": "ring", "kind": "chart", "x": "wide - 860", "y": 50, "w": 800, "h": 820, "size": 40, "chart": {"kind": "gauge", "data": "use", "most": 100, "after": "%"}, "come": {"how": "draw", "secs": 1.8}}, {"id": "say", "kind": "words", "text": "Old recordings take most of the disk", "x": 90, "y": 90, "w": 560, "size": 88, "side": "left", "level": "top", "leap": 1, "come": {"how": "rise", "secs": 0.7}}]}
