name 'macca-example-page'
author 'Macca'
version '1.0.0'
description "Exemple : une page web posée dans l'image du jeu (NUI), SendNUIMessage et RegisterNUICallback"

ui_page 'web/index.html'

files {
    'web/index.html',
    'web/style.css',
    'web/app.js',
    'web/fonts/*.ttf',
}

client_scripts {
    'bootstrap/cl_main.lua',
}
