---
name: GetPedMovementMode
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedMovementMode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the active movement mode. Returns zero if the component is missing.

```lua
GetPedMovementMode(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

Reads the active movement mode. Returns zero if the component is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetPedMovementMode(PlayerPedId()))
```
