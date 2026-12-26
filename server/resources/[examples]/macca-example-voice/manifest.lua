name 'macca-example-voice'
author 'Macca'
version '1.0.0'
description "Example: a sign for the voice chat, while the player talks, uses their radio or changes how far they are heard"

ui_page 'web/index.html'

files {
    'web/index.html',
    'web/style.css',
    'web/texts.js',
    'web/app.js',
}

client_scripts {
    'modules/voice/cl_voice.lua',
}
