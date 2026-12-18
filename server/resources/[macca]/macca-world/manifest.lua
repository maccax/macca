name 'macca-world'
author 'Macca'
version '1.0.0'
description "Le monde commun : l'heure, la météo et la police, les mêmes pour tous les joueurs ; la densité de la population (population_*Density)"

shared_scripts {
    'bootstrap/sh_main.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}

server_scripts {
    'bootstrap/sv_main.lua',
    'modules/**/sv_*.lua',
}
