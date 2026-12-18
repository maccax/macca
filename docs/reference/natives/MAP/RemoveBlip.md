---
name: RemoveBlip
kind: native
category: MAP
status: experimental
confidence: strong
---

# RemoveBlip

Removes a map marker through its handle slot and clears the slot on success.

```lua
RemoveBlip(blipRef: int64): void
```

## Parameters

- `blipRef` (int64): Blip ref.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding. Signature revised on 18/12/2026 from the reverse study; the description may predate it.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: DoesBlipExist, BlipAddModifier, SetBlipSprite, BlipAddForStyle
