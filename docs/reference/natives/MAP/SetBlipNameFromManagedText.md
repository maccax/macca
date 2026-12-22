---
name: SetBlipNameFromManagedText
kind: native
category: MAP
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
SetBlipNameFromManagedText(blip, text)
```
