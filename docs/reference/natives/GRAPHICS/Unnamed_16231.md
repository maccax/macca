---
name: Unnamed_16231
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# Unnamed_16231

Asks for a movie of the game.

```lua
Unnamed_16231(movie: Hash, restart: boolean, flag: boolean, variant: integer, secondFlag: boolean, position: number): integer
```

## Parameters

- `movie` (Hash): The movie, by the name or the hash of its path.
- `restart` (boolean): Role to confirm.
- `flag` (boolean): Role to confirm.
- `variant` (integer): Role to confirm; 0 is seen.
- `secondFlag` (boolean): Role to confirm.
- `position` (number): Role to confirm; perhaps where to start.

## Returns

The number of the movie, or -1.

## Notes

Experimental: called by its number, with exploration allowed. Read in the game, not tried yet.

See also: DrawRectRt, SetDrawTargetEntryPercentage

Nobody knows its real name yet: `Unnamed_16231` is a placeholder. An idea? Open an issue.
