# Your own clothes

A garment of the game in your colours, under a name of its own: a resource can add thousands of them. The garment it comes from stays as it is, and no file of the game is sent.

Put a list in the `stream` folder of your resource. Nothing to declare in the manifest.

```
my-shop/
├── manifest.lua
├── client.lua
└── stream/
    └── clothes.json
```

```json
{
  "format": 1,
  "clothes": {
    "my_blue_tee": { "like": "b0aaf489", "tints": [30, 0, 255] }
  }
}
```

Then it is a garment like any other, for you and for every player:

```lua
-- client.lua
RegisterCommand('tee', function()
    SetPedClothes(PlayerPedId(), 'my_blue_tee')
end)
```

| | |
|---|---|
| `like` | the piece of the game it comes from, eight digits: [GetClothesCatalog](../reference/functions/GetClothesCatalog.md) gives them. Its shape, its pictures and the place where it is worn are the same, unless you give yours |
| `tints` | a line of its palette, from 0 to 255, for each of its three parts |

Its name: small letters without accents, digits and `_`, a letter first, 40 at most. Start it with something of your own (`my_`), so that two resources never use the same.

Many garments have no palette: a pair of jeans, a printed t-shirt. They cannot be tinted, they take a picture of yours instead. The F8 console of the player says so.

## Your own picture on a garment

A logo, a pattern, a team shirt: put your picture in a `.ztd` of the same folder, and name it.

```json
{
  "format": 1,
  "clothes": {
    "my_club_tee": { "like": "5cd937c4", "picture": "my_club_tee.ztd" }
  }
}
```

- `like` is any garment. Its shape, its folds and its fabric stay; its own colours and patterns give way to your picture, shown as it is.
- The picture is laid flat, like a sewing pattern: front, back and sleeves each have their place. Start with a numbered grid to see where everything goes.
- 1024 × 1024 is plenty, 2048 at most; sides are powers of two.
- Whoever wears the original next to you keeps it as it is, and the other players of the server see yours.

## A hairstyle in another colour

A hairstyle has no palette. It takes a hair colour of the game instead, natural or not:

```json
{
  "format": 1,
  "clothes": {
    "my_pink_hair": { "like": "a0a8a4ca", "color": "hair_color_bright_pink" }
  }
}
```

`like` is a hairstyle, from `GetClothesCatalog('hair')`. `color` is the name of a hair colour, or its eight digits: `GetClothesCatalog('hairColor')` gives both. A piece has `tints` or `color`, never the two.

```lua
SetPedClothes(PlayerPedId(), 'my_pink_hair')
```

## Your own shape

A garment cut by you: three models in the same folder, and the name they share.

```json
{
  "format": 1,
  "clothes": {
    "my_jacket": { "like": "7a57edec", "shape": "my_jacket" }
  }
}
```

```
stream/
├── clothes.json
├── my_jacket_hi.zdd      the finest, from very near
├── my_jacket_mid.zdd     near, then at a middle distance
└── my_jacket.zdd         far away
```

- Each file holds one model, sewn on the skeleton of the game: start from the shape of `like`, whose bones and distances are right.
- The rest comes from `like`: its pictures, its colours, its fur, its laces, the way it moves, the place where it is worn and what it hides. Add `tints` or a `picture` to change its colours too.
- What is hidden under it stays what the original hides: under a longer jacket, the bottom of a t-shirt can show through.
- The same shape serves every state of the garment, open or closed.
- A model that would close the game stays at the server, and so does the list that names it: the console says which file, and why ([what a file must hold](stream.md#what-the-game-takes)).

## Limits

8,192 garments at most for the whole server.

A player whose Macca is older than 0.8.5 joins without an error, and does not see these garments. A player in 0.8.5 does not know `shape`: a garment that also has `tints` or a `picture` keeps the shape of the original, and with `shape` alone
all the garments of the same file are missing for this player. Put them in a file of their own, `stream/shapes.json` for instance: the others stay. A `picture` on a garment that has a palette is missing too, and on a garment like a pair of jeans the
original colours show instead.
