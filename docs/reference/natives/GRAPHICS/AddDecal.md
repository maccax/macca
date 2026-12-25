---
name: AddDecal
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# AddDecal

Projects a texture on the ground or on a wall, in a colour of yours.

```lua
AddDecal(decalType: Hash, position: vector3, direction: vector3, side: vector3, width: number, height: number, depth: number, red: number, green: number, blue: number, opacity: number, duration: number, isLongRange: boolean = false, isDynamic: boolean = false, useComplexCollision: boolean = false, option: boolean = false): integer
```

## Parameters

- `decalType` (Hash): The texture, by its name or its 32-bit hash.
- `position` (vector3): Centre of the decal, on the surface.
- `direction` (vector3): Where it is projected: vector3(0, 0, -1) for the ground.
- `side` (vector3): Its right side: it turns the picture.
- `width` (number): In metres, along side.
- `height` (number): In metres, across.
- `depth` (number): How far it reaches along direction; 0 for the default of the texture.
- `red` (number): 0 to 1, as an amount of light: a colour picked on a screen is converted first, (value / 255) ^ 2.2. #cc1a1a is 0.6, 0.01, 0.01.
- `green` (number): The same for green.
- `blue` (number): The same for blue.
- `opacity` (number): 0 to 1.
- `duration` (number): In seconds; -1 to keep it until RemoveDecal.
- `isLongRange` (boolean): Seen from further away.
- `isDynamic` (boolean): Effect not known yet.
- `useComplexCollision` (boolean): Follows the detailed shape of the surface.
- `option` (boolean): Effect not known yet.

## Returns

The number of the decal, for RemoveDecal; 0 if nothing was placed.

## Notes

Client only. Seen in game on 21/12/2026: the picture follows the ground, takes the colour, turns with side, and goes away after its duration or with RemoveDecal. The game has 466 textures (paint bands 0xE7E5BA92 and 0x49BB48AC, a ring 0x94AD7EE9, a soft disc 0xA91D3A60, a target 0x5FCF7A7A, footprints, blood, impacts). It lies on mud ruts too, stays visible about 100 m away with isLongRange, and some fifty at once are fine. A texture may leave empty margins: the band of 0xE7E5BA92 takes 77.5% of the width and 17% of the height of the picture, and sits 37.7% of the height below its centre, so make the decal larger and move it to put the band where you want it. Ask for the texture with RequestScriptedDecalTextures first.

## Example

```lua
local BAND = 0xE7E5BA92 -- a band of white paint
RequestScriptedDecalTextures(BAND)
Wait(700)
local place = GetEntityCoords(PlayerPedId()) - vector3(0, 0, 1.0)
local line = AddDecal(BAND, place, vector3(0, 0, -1), vector3(1, 0, 0), 4.0, 0.6, 0.0, 1.0, 0.8, 0.0, 1.0, -1.0)
Wait(10000)
RemoveDecal(line)
```

See also: RemoveDecal, RemoveDecalsInRange, RequestScriptedDecalTextures
