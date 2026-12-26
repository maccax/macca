---
name: TryGetGroupDisplayEntries
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetGroupDisplayEntries

Looks up a group record and its entries.

```lua
TryGetGroupDisplayEntries(key: integer): (boolean, bytes[16])
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are not known yet.

## Returns

- `found` (boolean): True when the game found it.
- `entries` (bytes[16]): The entries.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, entries = TryGetGroupDisplayEntries(0)
print(found, entries)
```
