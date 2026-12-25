---
name: GetEntityAlpha
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityAlpha

Returns the entity's opacity value.

```lua
GetEntityAlpha(entity: Entity): integer
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The opacity, from 0 to 255 (opaque).

## Notes

Client only. Checked in game on 22/12/2026: 255 by default, and the number given to SetEntityAlpha. A vehicle just created gives 0 while the game makes it appear, about one second, then 255 at once: from the next frame it is drawn sharp (fourteen cars filmed in game on 25/12/2026). It is the surest way to know that a car can be shown, as long as nobody calls SetEntityAlpha on it before: this function would answer 255 at once, with the car still appearing.

## Example

```lua
-- true once the car is really on the screen, false after four seconds
local function shown(car)
    local limit = GetGameTimer() + 4000
    while GetEntityAlpha(car) < 255 and GetGameTimer() < limit do Wait(0) end
    return GetEntityAlpha(car) == 255
end
```

See also: SetEntityAlpha, IsEntityVisible, IsVehicleHighDetail
