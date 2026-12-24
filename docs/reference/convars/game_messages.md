---
name: game_messages
kind: convar
set_with: setr (also sent to every player)
default: -1
read_by: player
---

# game_messages

The messages the game shows on its own: hunger, "Map updated", help, banners and notifications. 1 shows them, as in the game alone; 0 hides them; -1 (the default) hides them only with game_scripts minimal. The text messages of the characters of the story show only with 1. The subtitles, the place names and the race clock are not touched, nor are your own pages.

## Values

-1, 0 or 1

## Example

```cfg
setr game_messages -1
```
