---
name: ClearScriptPedFacialOverride
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearScriptPedFacialOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
