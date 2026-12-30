# Mini window
- REQ-040 Frameless, rounded, 168x104, not resizable: value, unit button (cycles w/m, k/s, k/m), three custom title buttons.
- REQ-041 Red closes (hides, app keeps running), yellow minimizes, blue pins: hollow = off, filled = on. If a floating panel cannot minimize, ask the user before changing behaviour.
- REQ-042 Draggable from everywhere except buttons. First click on a button works even when another app is focused; never steals keyboard focus.
- REQ-043 Pinned: above other windows, on all Spaces and above full-screen apps (likely needs NSPanel + collectionBehavior), also when the Dock icon is shown.
- REQ-044 Remembers position, visibility, pin. Off-screen position (monitor removed) is pulled back.
- REQ-045 States: idle "0" muted, typing, paused, no access.
- REQ-046 Light/dark follows system; override in settings.
- REQ-047 While the window is open the app is in the Dock and Cmd+Tab (decision 005). Unpinned it behaves like a normal window: clicking or selecting the app brings it forward.
