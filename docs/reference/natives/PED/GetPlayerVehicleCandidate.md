---
name: GetPlayerVehicleCandidate
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPlayerVehicleCandidate

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the vehicle selected for the local player or a null handle.

```lua
GetPlayerVehicleCandidate(allowSearch: boolean, restrictSearch: boolean): Entity
```

## Parameters

- `allowSearch` (boolean): Allows the extra search path when the second option permits it.
- `restrictSearch` (boolean): True disables the extra search, observed true.

## Returns

Returns the vehicle selected for the local player or a null handle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetPlayerVehicleCandidate(true, true))
```
