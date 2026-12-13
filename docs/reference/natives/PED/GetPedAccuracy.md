---
name: GetPedAccuracy
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedAccuracy

Returns the ped’s shooting accuracy setting.

```lua
GetPedAccuracy(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The ped’s shooting accuracy setting.

## Notes

Client only.

## Example

```lua
print(GetPedAccuracy(PlayerPedId()))
```

See also: SetPedAccuracy
