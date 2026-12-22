---
name: GetPedCombinedDirtLevel
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedCombinedDirtLevel

Adds two separately capped dirt levels. The result may exceed one.

```lua
GetPedCombinedDirtLevel(ped: Ped): number
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Adds two separately capped dirt levels. The result may exceed one.

## Notes

Client only. Read in game on 22/12/2026: 1.085 for a main character at the start, 1.0 after ClearPedEnvDirt (the environment part was 0.085); the copy of another player went from 0.02 to 0.8 in a minute.

## Example

```lua
print(GetPedCombinedDirtLevel(PlayerPedId()))
```
