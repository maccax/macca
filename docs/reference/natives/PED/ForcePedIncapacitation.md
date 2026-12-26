---
name: ForcePedIncapacitation
kind: native
category: PED
status: experimental
confidence: strong
---

# ForcePedIncapacitation

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Attempts to incapacitate a ped through pelvis damage. The return value only confirms that the ped was found.

```lua
ForcePedIncapacitation(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Attempts to incapacitate a ped through pelvis damage. The return value only confirms that the ped was found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- a guard out of action, but alive
local function knockOut(guard)
    return ForcePedIncapacitation(guard)
end
```
