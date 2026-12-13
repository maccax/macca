name 'macca-example-natives'
author 'Macca'
version '1.0.0'
description 'Exemple : appeler les natives du jeu depuis Lua (position, cap, santé, heure du jeu)'

client_scripts {
    'bootstrap/cl_main.lua',
    'modules/**/cl_*.lua',
}
