---
name: GetBlockingOfNonTemporaryEvents
kind: native
category: PED
status: stable
confidence: strong
---

# GetBlockingOfNonTemporaryEvents

Reads the ped's non-temporary event blocking state.

```lua
GetBlockingOfNonTemporaryEvents(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.

## Returns

True when blocking is enabled.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetBlockingOfNonTemporaryEvents(PlayerPedId()))
```
