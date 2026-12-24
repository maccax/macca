---
name: SetPedToRagdollWithRequest
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedToRagdollWithRequest

Makes a ped fall.

```lua
SetPedToRagdollWithRequest(ped: Ped, request: table = nil): boolean
```

## Parameters

- `ped` (Ped): The ped.
- `request` (table): Optional: how it falls, and for how long. Its fields are below. Bytes made with string.pack still work.

### The fields of `request`

| Field | Type | Without it | Meaning |
|---|---|---|---|
| `kind` | name or hash | 0x1D381118 | The kind of fall; without it, the ordinary one. |
| `min` | integer | 1000 | The shortest time on the ground, in milliseconds. |
| `max` | integer | 1000 | The longest. |

## Returns

true when the request was taken; the fall itself shows in IsPedRagdoll.

## Notes

Client only. Seen in game on 20/12/2026. The game only does it near this player: up to about 30 metres when the ped is on the screen, about 5 metres when it is not. Further, it answers true and nothing happens (22/12/2026). Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetPedToRagdollWithRequest(PlayerPedId(), { min = 2000, max = 2000 })
```

See also: SetPedCanRagdoll, IsPedRagdoll
