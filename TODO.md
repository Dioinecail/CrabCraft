Stuff to do:

+ - Add new empty layer and set it as active when creating new document
+ - Remove the quickswap thing when you hold a tool for too long and let go so it doesnt go back to the previous tool
+ - Add ignoring the Alt key windows menu cuz who the fuck uses Alt to open Menus in 2026
+ - Add eraser mode for the brush
+ - Change eraser mode to color mode after color picking
+ - Change so that Brush Angle doesnt flip with the view
+ - Fix focus mode canvas moving
+ - Add brush preset caching it's own size
+ - Fix Color Wheel stretching out, it should be square at all times
- Allow eraser at the back of the pen to work as an eraser
- Add crash logs collecting to a file even in release builds
- Move layer buttons to the top (new layer, group, mask etc.) CSP style
   - Add button to toggle Clipping Mask
   - Remove the button toggles array from the right side of the canvas
- Double Click to change background color
- Add indicator under Foreground and Background colors that shows if Eraser Mode is enabled
- Add sound effects? question mark? https://github.com/RustAudio/rodio
+ - Add session duration timer
   + - Fix session time minutes not resetting after 60 and just going to 100+
   + - Add total file duration timer in Info panel
- Fix stupid double onion ring around the brush cursor (should be 1 onion ring)
+ - Add liquify tool for real
  / - Optionally fix liquify modal window brush size shortcuts be the same as normal brush size shortcuts (right now its defaulted to [ and ] ) | redundant, not needed
- Make brushes save between sessions (size)
/- Remember last selected tool when the app starts | weird design choice that using a shortcut for the tool does not fire the same event for selecting a tool explicitly will have to investigate further
/- Add autosaving every 5/10/15 minutes if document was saved before | Not needed because it already has autosaving but for crash recovery
- Add "Keep" toggle to panels that prevents them from hiding when switching to tab/untab mode
+ - Make .crab a default extension when trying to save a new document
- Add `ultimate` eraser (eraser tool that can erase all layers at once (except locked ones))
- Fix brush rotating with the view as well (previously only fixed the mirroring of the view)
- Clear document history after creating a new document and making a new layer to prevent user from accidentally undoing the new layer creation

Big Ones
- Brush Engine rework (multi-threaded paint stroke) | pulled brush improvements from main repo