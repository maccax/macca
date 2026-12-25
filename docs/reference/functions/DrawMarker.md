---
name: DrawMarker
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawMarker

Draws a marker of the game in the world, for this frame.

```lua
DrawMarker(type: Hash, posX: number, posY: number, posZ: number, dirX: number, dirY: number, dirZ: number, rotX: number, rotY: number, rotZ: number, scaleX: number, scaleY: number, scaleZ: number, red: integer, green: integer, blue: integer, alpha: integer, bobUpAndDown?: boolean, faceCamera?: boolean, unused?: integer, rotate?: boolean): boolean
```

## Parameters

- `type` (Hash): The shape, by its name: MARKERTYPE_ARROW (an arrow), MARKERTYPE_CYLINDER (a cylinder that fades upwards) or MARKERTYPE_RING (a flat ring).
- `posX` (number): X of the place. A vector3 can replace three numbers, here and below.
- `posY` (number): Y of the place.
- `posZ` (number): Z of the foot of the marker.
- `dirX` (number): Where it points; three zeros to leave it standing.
- `dirY` (number): Y of the direction.
- `dirZ` (number): Z of the direction.
- `rotX` (number): Rotation around X, in degrees.
- `rotY` (number): Rotation around Y, in degrees.
- `rotZ` (number): Rotation around Z, in degrees.
- `scaleX` (number): Width in metres, 1.0 by default.
- `scaleY` (number): Depth in metres.
- `scaleZ` (number): Height in metres.
- `red` (integer): Red, 0 to 255.
- `green` (integer): Green, 0 to 255.
- `blue` (integer): Blue, 0 to 255.
- `alpha` (integer): Opacity, 0 to 255.
- `bobUpAndDown` (boolean): true: it goes up and down.
- `faceCamera` (boolean): true: it turns to the camera.
- `unused` (integer): Nothing.
- `rotate` (boolean): true: it spins.

## Returns

true when it is drawn. false when the game has no such shape, or when this frame already has 128 markers.

## Notes

Client only. To call at every frame. The game draws it, with its own light and depth: walls, vehicles and people hide it. 128 in one frame, all resources together. Its three shapes are loaded as the player arrives, since Macca 0.7.1: the first one shows at once. Seen in game on 20/12/2026. Angles in degrees since Macca 0.4.8.

## Example

```lua
CreateThread(function()
    local garage = vector3(120.0, -40.0, 7.0)
    while true do
        local wait = 500
        if #(GetEntityCoords(PlayerPedId()) - garage) < 30.0 then
            wait = 0
            DrawMarker('MARKERTYPE_CYLINDER', garage, 0, 0, 0, 0, 0, 0, 1.5, 1.5, 0.8, 255, 200, 0, 160)
        end
        Wait(wait)
    end
end)
```

See also: IsEntityAtCoord
