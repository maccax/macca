---
name: GetPedStoredWetnessAmount
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedStoredWetnessAmount

Reads a stored wetness value without combining other contributions.

```lua
GetPedStoredWetnessAmount(ped: Ped): number
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Reads a stored wetness value without combining other contributions.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetPedStoredWetnessAmount(PlayerPedId()))
```
