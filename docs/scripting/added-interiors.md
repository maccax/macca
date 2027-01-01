# Your own interiors

A shop, a flat, a garage: a real interior, that the game treats like one of its own. It knows which room the player is in, draws only what can be seen from there, and lights it apart from the outside.

An interior is a few files in the `stream` folder of your resource. Nothing to declare in the manifest.

```
my-shop/
├── manifest.lua
└── stream/
    ├── my_shop_place.zmap    where it goes in the world
    ├── my_shop_types.ztyp    its plan: the rooms, the openings, and what stands in them
    ├── my_shop_room.zdr      what is seen: floor, walls, ceiling
    ├── my_shop.zbn           what stops a character: floor and walls
    └── my_shop.zmt           where each room begins and ends
```

- The `.zbn` and the `.zmt` carry **the name of the plan**, the one written in the `.ztyp`: here `my_shop`. The other names are free.
- They are files of this game. The tool that makes them is not public yet.

## What the plan needs

| | |
|---|---|
| rooms | from 1 to 31, the outside included |
| volumes | the `.zmt`: where each room begins and ends. Two rooms that lead to each other touch at their opening, the thickness of a wall or of a floor included: in a gap, a player who stops is outside, and stays there |
| openings | four corners each, between two rooms of the plan, or between a room and the outside. A doorway or a window without one is a wall: nothing is drawn behind it |
| objects | one at least, in a room: the walls themselves will do. Without any, the game never makes the interior |

## What stands in it

The plan lists its objects by name, with their place and how they are turned: yours, declared in one of your `.ztyp`, and **those of the game**. Nothing of the game is sent, a name is enough.

- A lamp of the game lights your room. Each room also has a mood, one of the [filters of the game](../reference/screen-filters.md) written in the plan: without one, a room is nearly black in daylight. The ones it uses most in its own rooms: `Modular_Warm_Yellow_Mid`, then `Modular_Cool_Blue_Mid`.
- **The walls, the floor and the reflections of one of the game's own interiors** are known to the game only next to that interior: placed elsewhere under their name, they do not appear, and the console says how many are missing. To use them again,
  declare them in the `.ztyp` of your interior under a name of yours: take the record of the game, change its name, and keep the file it shows, its dictionary of pictures and its box.
- A door goes with the opening it closes, next to its frame. Players push it, as everywhere in the game. The one of the entrance can also be outside, with the building, in [a list](stream.md#put-your-objects-in-the-world): the
  game does so with most of its own.

## If something is wrong

The game stops dead on a plan that contradicts itself, or on a map that calls for a plan it does not have. Macca looks at them before the game does: the files that are wrong stay out, and the console says which one and why. The rest of the resource starts.

| In the console | |
|---|---|
| `it poses an interior ... that no .ztyp of the resources describes` | the `.ztyp` is missing, or its plan has another name than the one the map asks for |
| `the game did not take the interiors of ...` | the `.ztyp` is there, but the game refused it |
| `its interior has no .zbn with the name of its plan` | the room is there, and you walk through its walls |
| `the game does not know ... of its models` | the room is there without them: a name with a mistake, a `.ztyp` that is missing, or a piece of one of the game's own interiors, to declare under a name of yours |

## The building around it

In the game, an interior is always inside a building, and the building belongs to the outside. A room alone in the open works, but **it rains in it**: the rain is stopped by what stands outside, never by the ceiling of a room. A roof is
enough, an object of yours placed above by [a list](stream.md#put-your-objects-in-the-world).

The same goes for the walls seen from the street. The game draws a room through its openings only: seen from behind, a shop whose outer walls are in its rooms leaves nothing but its shadow. So, face by face:

- a face goes with the room it looks at;
- a face that looks at no room, outer wall or roof, goes in an object of its own, placed by the list;
- between two rooms, the thickness of the wall around the opening goes with both.

## Good to know

- To know when a player is inside: [`GetInteriorFromEntity`](../reference/natives/INTERIOR/GetInteriorFromEntity.md) and [`GetRoomKeyFromEntity`](../reference/natives/INTERIOR/GetRoomKeyFromEntity.md).
- An interior stays with its place, like the rest of the map: stopping the resource does not take it away, and a file changed in the meantime is seen by joining again.
- To add a building that nobody enters, a plain object is enough: [your own models](stream.md).
