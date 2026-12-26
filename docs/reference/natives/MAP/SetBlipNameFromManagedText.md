---
name: SetBlipNameFromManagedText
kind: native
category: MAP
status: stable
confidence: verified
---

# SetBlipNameFromManagedText

Sets the blip name from the supplied text.

```lua
SetBlipNameFromManagedText(blip: integer, text: int64): void
```

## Parameters

- `blip` (integer): Existing blip ID.
- `text` (int64): Managed text reference, not a raw string.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetBlipNameFromManagedText(0, 0)
```
