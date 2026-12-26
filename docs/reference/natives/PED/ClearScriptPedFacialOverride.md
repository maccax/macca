---
name: ClearScriptPedFacialOverride
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearScriptPedFacialOverride(PlayerPedId())
```
