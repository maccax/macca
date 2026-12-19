---
name: SetAllRandomPedsFleeThisFrame
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetAllRandomPedsFleeThisFrame

Requests that ambient peds flee from the player for this frame.

```lua
SetAllRandomPedsFleeThisFrame(playerPed: Ped): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAllRandomPedsFleeThisFrame(PlayerPedId())
```

See also: DoesEntityExist, IsEntityAPed
