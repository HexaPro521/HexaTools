# HexaTools

More than sixty small tools in one app, for Windows, Linux, Android and the browser. Written in Rust.
Nothing is sent anywhere: everything is worked out on the device, without internet.

    cargo build --release          # target/release/hexatools
    hexatools qr                   # opens one tool at once

## The tools

- **Numbers**: calculator with functions and names, units, percentages, tip, loan, savings, number systems and Roman numerals, fractions, shapes, average of grades.
- **Time**: stopwatch, several timers with a bell, focus timer, world clock, days between dates, date calculator, age, Unix time, countdown to a day, moon.
- **Text**: word counter, upper and lower case, sorting and tidying lines, find and replace with patterns, filler text, Morse,
  comparing two texts, tables for Markdown, how often each letter stands there.
- **Codes**: makes and reads QR codes, makes barcodes, passwords, Base64 and others, checksums, JSON, UUIDs.
- **Pictures and colours**: changes size and kind of a picture, colours in all notations, contrast, colours of a picture, screen test.
- **Chance**: dice, coin, random numbers, pick from a list, a wheel to spin, teams.
- **Sound**: metronome, tone, noise to sleep with.
- **Everyday**: compares prices, kitchen measures, recipes for more people, cost of a trip, body mass index, scoreboard, shopping list, habits, reaction test, typing test,
  counters, ruler.
- **Files** (Windows and Linux only): renames many files, finds doubles, shows what takes up space.

Search with Ctrl+K; Enter opens the first tool that fits. The star puts a tool with the favourites. Escape goes back.
Timers, the metronome and the noise go on while another tool is open.

## Limits

- Timers ring only while HexaTools is open. Phones can stop apps that are in the background: for waking up, use a real alarm clock.
- The ruler has to be set to your screen once, with a bank card.
- There are no tools that need the internet, such as exchange rates.
- Doubles go to the recycle bin, never away for good, and one of each always stays.
