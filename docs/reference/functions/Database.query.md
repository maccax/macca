---
name: Database.query
kind: function
category: DATA
status: stable
confidence: verified
---

# Database.query

Reads rows in the database of the server (MariaDB, MySQL or PostgreSQL), shared by every resource.

```lua
Database.query(sql: string, values: table?): table[]
```

## Parameters

- `sql` (string): One query, with a '?' for each value. Never join a value into the text: that is how a player rewrites your query.
- `values` (table?): One value per '?', in order: texts, numbers, booleans. An empty one is written Database.null: a nil is refused, so that a forgotten variable never becomes an empty value in silence.

## Returns

The rows, one table per row, with the names of the columns as keys. An empty cell is nil.

## Notes

Server only, in a thread or an event handler: the script waits, the server does not. An error of the database is an error of your script: pcall catches it. The address of the database is database_url, in data/secrets.cfg; without it, the call is an error. Whole numbers over 2^53 come as text; a BOOLEAN column gives true or false; dates come as text.

## Example

```lua
-- the cars of the player number 12
CreateThread(function()
    for _, car in ipairs(Database.query('SELECT plate, model FROM cars WHERE owner = ?', { 12 })) do
        print(car.plate, car.model)
    end
end)
```

See also: Database.single, Database.execute
