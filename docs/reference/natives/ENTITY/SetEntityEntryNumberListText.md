---
name: SetEntityEntryNumberListText
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityEntryNumberListText

Builds a number list for an entity entry. Nonnegative values use decimal notation. Minus one skips a position and minus two inserts special text.

```lua
SetEntityEntryNumberListText(entity: Entity, entryKey: integer, alternateFormat: boolean, numberA: integer, numberB: integer, numberC: integer, numberD: integer, numberE: integer, numberF: integer, numberG: integer, numberH: integer): void
```

## Parameters

- `entity` (Entity): World entity to resolve.
- `entryKey` (integer): Text entry key.
- `alternateFormat` (boolean): Changes the list separator.
- `numberA` (integer): Number at position 1 in the list.
- `numberB` (integer): Number at position 2 in the list.
- `numberC` (integer): Number at position 3 in the list.
- `numberD` (integer): Number at position 4 in the list.
- `numberE` (integer): Number at position 5 in the list.
- `numberF` (integer): Number at position 6 in the list.
- `numberG` (integer): Number at position 7 in the list.
- `numberH` (integer): Number at position 8 in the list.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityEntryNumberListText(PlayerPedId(), 0, true, 0, 0, 0, 0, 0, 0, 0, 0)
```
