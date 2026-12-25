---
name: ClearScriptPedFacialOverride
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearScriptPedFacialOverride

Releases the ped's facial override held by the current context.

```lua
ClearScriptPedFacialOverride(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearScriptPedFacialOverride(PlayerPedId())
```
