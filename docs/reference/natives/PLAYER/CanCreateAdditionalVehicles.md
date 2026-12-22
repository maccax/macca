---
name: CanCreateAdditionalVehicles
kind: native
category: PLAYER
status: stable
confidence: strong
---

# CanCreateAdditionalVehicles

Checks whether the tracked total including pending requests and additional vehicles would stay at or below one hundred.

```lua
CanCreateAdditionalVehicles(extraVehicles: integer): boolean
```

## Parameters

- `extraVehicles` (integer): Number of additional vehicles to allow for, from 0 to 100.

## Returns

Checks whether the tracked total including pending requests and additional vehicles would stay at or below one hundred.

## Notes

Client only. Checked in game on 21/12/2026: true for 5 more, false for 100.

## Example

```lua
print(CanCreateAdditionalVehicles(0))
```
