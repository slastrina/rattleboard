---
name: rattleboard
description: Put short notices, and on flip dots pictures and animations, on the user's Rattleboard message board with the rattleboard MCP tools (send_message, show_status, draw and others). Use it when a long task finishes, something fails, or you need the user's input and they may not be watching the screen. Also use it when the user asks you to put something on their board.
---

# Rattleboard

Rattleboard is a message board of split flaps or flip dots on the user's desk or wall. They see it from across the room, so a message there is an interruption. Make each one count.

## When to post

- **A long task finished.** Builds, test runs, migrations, refactors or research that took minutes. Say what happened: `TESTS PASSED`, `DEPLOY DONE`.
- **Something failed** and needs the user: `BUILD FAILED` and the module or step, short.
- **You need input** and are blocked, for example waiting on a decision, a permission or a credential: `NEED YOUR INPUT`.
- **The user asked** you to put something on the board.

Don't post routine progress, every step of a plan, or anything the user is clearly watching happen. Post **a few messages per session at most**, and not two in a row for the same thing. If the user says to stop, stop.

## How to write it

- The board is **6 rows of 22 characters** unless `list_boards` says otherwise (compact is 3 × 15, large is 8 × 30). Aim for 1–3 short lines. Text past the last row is cut off, and the tool's result tells you when that happened.
- Text is upper-cased, word-wrapped and centred. To break a line yourself, put a real line break in the text (a newline character in the JSON string, which JSON writes as `\n`). Don't type `/n`: `/` is a character on the board, so it shows up, and the `n` with it.
- Only A–Z, 0–9, space and `! @ # $ ( ) - + & = ; : ' " % , . / ? °` show up. Emoji, accents and other symbols show as blanks.
- Add a **colour chip** with `color`: `green` for success, `red` for failure, `yellow` or `orange` for needs-attention, `blue` or `violet` for information.
- Lead with the outcome and leave out details the user can read in the terminal. `TESTS PASSED` on one line and `412 OK IN 3M` on the next is better than a sentence.

## Which tool

- `show_status`: a **temporary** state, such as `DEPLOYING…` or `RUNNING TESTS`. It shows once and goes away after `seconds` (15 by default); the board then goes back to what it would otherwise show (the previous message, or the user's Sources rotation). Prefer it for anything that won't matter in a minute.
- `send_message`: a result that should **stay up** until something replaces it, like done, failed or needs you. It takes `board` to send to one of the user's other boards or groups by name. Call `list_boards` first if you don't know the names.
- `draw`: a picture or animation, on a board of **flip dots** (see below).
- `play_sequence`: a few frames in a row, such as a countdown. Use it rarely.
- `send_layout`: an exact grid of character codes (0–71), for pictures or precise placement.
- `get_board`: what the board shows now. Check it before replacing something the user put up themselves.

`send_message` and `show_status` take `priority: "alert"`, which still pops up while the user's Focus or Do Not Disturb holds other messages. Use it only when something needs the user now (a production outage, a failure they're waiting on), never for routine results.

## Drawing on flip dots

`list_boards` says which boards have flip dots and how many (132 × 48 on a standard board). There, `draw` can say more than words: a tick, a score, a bar chart of results, a progress bar, a small celebration. A board of split flaps shows `text` instead, so always say the same thing in `text`.

- Describe the picture as `shapes`, drawn in order: `text`, `rect`, `line`, `circle` and `pixels` (rows of characters, one a dot). (0,0) is the top left. Leave out `x` or `y` on text and pixels to centre them.
- **Animate** by giving a number a list: `"x": [0, 100, 0]` moves there and back over `duration` seconds. A loop is smooth when it ends where it began. `from` and `until` say when a shape shows, and `frames` flips through pictures.
- **Look at the picture in the answer.** If something is cut off or overlaps, fix it. Use `preview_only` first for anything complicated.
- Make it bold: main words at `scale` 2 or 3 (a character is 6 × 8 dots times the scale, so at scale 3 a standard board fits 7 across), one idea, plenty of empty space.
- Many boards have dots of one colour, where red and green look the same. Say it in words or shapes too.
- Give it `seconds` (say 20) unless it should stay up. An animation that never stops is distracting, so for one that stays, use `loop: false`.

## Examples

- Tests passed, on flip dots: `draw` with text `TESTS PASSED`, `seconds` 20 and shapes `{"type": "text", "text": "412 OK", "scale": 3, "y": 8}` and `{"type": "rect", "x": 6, "y": 38, "w": [0, 120], "h": 4}`, with `loop` false: the bar fills up under the number.

- After a 10-minute test run passes: `send_message` with text `TESTS PASSED` and color `green`.
- Blocked on a question: `send_message` with `NEED YOUR INPUT` and `API DESIGN` on two lines, and color `yellow`.
- Starting a deploy you'll report on later: `show_status` with text `DEPLOYING` and seconds `120`.

If a tool reports that Rattleboard isn't reachable, tell the user once that they can open Rattleboard and turn on Settings → API server. Don't keep retrying.
