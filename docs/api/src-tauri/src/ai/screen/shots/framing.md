# src-tauri/src/ai/screen/shots/framing.rs

Works out a zoom that shows a thing whole, with room around it, and does not run through other things. It also says what a given zoom shows and what its edge cuts.

## CLOSEST

The largest scale. Beyond it a recording is only blown up.

## TIGHT

The largest scale when one line or one number is to fill the picture (`tight`).

## LEAST

The smallest scale. Below it the whole picture shows the thing as well.

## ROOM

The room on each side, as a share of what the zoom shows.

## EDGE

A thing this near to the edge counts as cut. Letters that touch the edge look cut as well.

## OUTSIDE

This far beside the picture a thing is out of it. Anything of it that can be seen counts as cut, also a single digit.

## NOTICED

A cut is only told from here on. The edge of a chart or a large card may well lie outside.

## SMALL

Up to this size a thing is one that somebody uses, such as a button or a row, and counts as badly cut.

## SCALES

How many scales are tried.

## CLOSER

How much closer than the closest scale asked for a zoom may go when that keeps a scrap of something out of the picture.

## WIDER

Down to which part of the asked scale it may go for the same reason.

## UNSEEN

This far off the middle a dialog may stand without any cost.

## SHIFTS

How many places to each side are tried at every scale.

## GROUND

How much empty ground beside the window counts against a framing. A thing in a corner stands a little off the middle instead.

## NEARLY

When this much of a dialog is in the picture, the zoom shows all of it and puts it in the middle.

## BESIDE

How much it counts that a thing stands off the middle, by the square of how far. A little beside it is fine, and keeps a side bar out of the picture. Only a dialog has to be in the middle.

## DIALOG

The sizes a dialog or a card has. Anything larger is the page, a table or a wide chart, whose middle is not where to look.

## Shot

Where the camera looks, its scale, the part of the recording it shows, and the things that its edge runs through.

## into

From shares of the recording to shares of the finished picture, by where the window lies.

## back

The other way.

## seen

What a zoom to a place shows of the finished picture. The camera never looks past its edge.

## smooth

A soft step from 0 to 1 between two values.

## cut

How badly the edge runs through a thing, 0 to 1. Words cut along their length are worst, then words that the side of the picture reaches far into and large letters of which anything at all is left, then small surfaces. A scrap of small letters at the edge hardly counts. A part that reaches around everything is the ground of the picture and is not cut.

## worst

The things that are cut noticeably, worst first.

## slice

A narrow slice of a side bar or of the next column. It belongs in the picture whole or not at all, so a framing with one costs more (`a_side_bar_is_in_the_picture_whole_or_not_at_all`).

## around

The dialogs and cards that a thing lies in.

## middle

The middle to look at in one direction: of the largest thing around that still fits.

## ground

How much the empty ground beside the window counts. A thin strip of it at the edge looks like a mistake and costs more.

## shown

What a zoom to a place shows. What its edge runs through is named, and so is a side bar of which only a strip is left: a place chosen by hand often has one.

## frame

The best zoom on a part, no closer than `closest`: it tries scales down to about half of the largest and places around the middle, and weighs what is cut against how far off the middle and how small the thing would be. It keeps to the middle of the dialog the thing lies in and shows that whole when it nearly fits; what lies beside the dialog matters less. `None` when going closer gains nothing.
