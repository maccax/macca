---
name: SetModelAsNoLongerNeededByKey
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetModelAsNoLongerNeededByKey

Releases the model request for a key. The model may remain loaded.

```lua
SetModelAsNoLongerNeededByKey(modelKey: integer): void
```

## Parameters

- `modelKey` (integer): Key used to request the model by key.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetModelAsNoLongerNeededByKey(0)
```
