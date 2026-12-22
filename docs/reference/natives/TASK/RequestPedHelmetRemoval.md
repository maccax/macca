---
name: RequestPedHelmetRemoval
kind: native
category: TASK
status: stable
confidence: verified
---

# RequestPedHelmetRemoval

Requests helmet removal. It can return true for a ped who is already bareheaded.

```lua
RequestPedHelmetRemoval(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Requests helmet removal. It can return true for a ped who is already bareheaded.

## Notes

Client only. Checked in game on 21/12/2026: the helmet comes off within a few seconds.

## Example

```lua
print(RequestPedHelmetRemoval(PlayerPedId()))
```

See also: RequestPedHelmetFromKit
