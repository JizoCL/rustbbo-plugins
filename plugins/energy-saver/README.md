# Energy Saver

Jizo (habbo.es) · Rustbbo SDK 1.4.0

Energy Saver starts off each session. Enter a command in chat to turn it on. Repeat it to turn it off, or enter the other command to switch modes.

- `:eco` caps the game at 30 FPS and preserves visual effects.
- `:ecomax` uses the same limits and hides pets, dances and effects of other players and bots on your screen. Switch to `:eco` to interact with pets.

The cap drops to 5 FPS only when the hotel marks your avatar as away and there has been no detected keypress or click for 30 seconds. Each detected keypress or click restores 30 FPS and restarts the countdown, even over a window. Rustbbo filters ordinary typed characters in text fields. A click in the window works without moving your avatar.

The users permission lets the plugin follow your avatar’s away status and receive clicks. It stores no typed text and sends nothing to external services. Actual savings depend on the room and device.

## Español

El ahorro empieza apagado en cada sesión. Escribe un comando en el chat para activarlo. Repítelo para apagarlo o escribe el otro para cambiar de modo.

- `:eco` limita el juego a 30 FPS y conserva los efectos visuales.
- `:ecomax` usa los mismos límites y oculta en tu pantalla las mascotas, los bailes y los efectos de otros jugadores y bots. Vuelve a `:eco` para interactuar con mascotas.

El límite baja a 5 FPS solo si el hotel marca a tu avatar como ausente y pasan 30 segundos sin detectar teclas ni clics. Cada pulsación o clic detectado restablece los 30 FPS y reinicia la cuenta, incluso sobre una ventana. Rustbbo filtra los caracteres que escribes en campos de texto. Puedes hacer clic en la ventana sin mover a tu avatar.

El permiso de usuarios permite detectar el estado de ausencia de tu avatar y recibir clics. El plugin no guarda lo que escribes ni envía datos a servicios externos. El ahorro real depende de la sala y del equipo.
