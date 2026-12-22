---
name: TaskGoStraightToCoord
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskGoStraightToCoord

Directs the ped to travel straight towards a destination described by a movement record.

```lua
TaskGoStraightToCoord(ped: Ped, movementData: table): void
```

## Parameters

- `ped` (Ped): Character receiving the order.
- `movementData` (table): Where to go, and how. Its fields are below. Bytes made with string.pack still work.

### The fields of `movementData`

| Field | Type | Without it | Meaning |
|---|---|---|---|
| `position` | vector3 | required | Where to go. |
| `speed` | number | 1 | 1.0 walks, 2.0 runs, 3.0 sprints. |
| `timeout` | integer | -1 | Gives up after that many milliseconds; -1: never. |
| `distance` | number | 0.5 | How close is close enough. |
| `heading` | degrees |  | Where to look once there, in degrees; without it, as it comes. |

## Returns

No return value.

## Notes

Client only. Seen in game on 20/12/2026.

## Example

```lua
TaskGoStraightToCoord(PlayerPedId(), { position = vector3(120.0, -40.0, 8.0), speed = 1.0, timeout = 10000, heading = 90.0 })
```

See also: TaskGoToEntity
