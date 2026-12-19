---
name: GetPedBlackboardScriptFloatScaled
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedBlackboardScriptFloatScaled

Reads the ped's script blackboard float, multiplies it by one thousand and returns the integer part as a 32-bit value.

```lua
GetPedBlackboardScriptFloatScaled(ped: Ped, key: Hash): uint32
```

## Parameters

- `ped` (Ped): Ped whose component is accessed.
- `key` (Hash): Key for the floating-point value on the ped.

## Returns

Unsigned 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBlackboardScriptFloatScaled(PlayerPedId(), key))
```
