name 'macca-spawn'
author 'Macca'
version '1.0.0'
description "Spawns the player: a point of the server, the ground loaded, the character you want, then playerSpawned"

shared_scripts {
    'bootstrap/sh_main.lua',
    'locales/*.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}
