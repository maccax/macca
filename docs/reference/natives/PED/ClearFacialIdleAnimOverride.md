---
name: ClearFacialIdleAnimOverride
kind: native
category: PED
status: stable
confidence: strong
---

# ClearFacialIdleAnimOverride

Clears the override for the ped's idle facial animation.

```lua
ClearFacialIdleAnimOverride(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearFacialIdleAnimOverride(PlayerPedId())
```

See also: SetPedCanUseAutoConversationLookat, PlayFacialAnim
