---
name: ClearFacialIdleAnimOverride
kind: native
category: PED
status: stable
confidence: verified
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

Client only. Seen in game on 24/12/2026, standing, walking and riding a motorbike, on men and women. It does not stop a facial animation that is playing: the mouth went on for more than two seconds. Play a calm face instead (PlayFacialAnim).

## Example

```lua
ClearFacialIdleAnimOverride(PlayerPedId())
```

See also: SetPedCanUseAutoConversationLookat, PlayFacialAnim
