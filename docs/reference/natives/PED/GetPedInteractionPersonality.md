---
name: GetPedInteractionPersonality
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedInteractionPersonality

Reads the ped's interaction personality identifier.

```lua
GetPedInteractionPersonality(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped's interaction personality identifier.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedInteractionPersonality(PlayerPedId()))
```

See also: SetPedInteractionPersonality
