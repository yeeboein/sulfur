# Every tool, and how it was tested

142 tools with 567 options. Made by `scripts/tools_doc.py` from the last full test run on: Arch wayland, Debian wayland, Debian x11, Fedora wayland, Ubuntu system.

| | Meaning | Options |
| --- | --- | --- |
| ✅ Live | Changed on a running system. Plasma, KWin or the program concerned reported the new value, and undo put the old one back | 175 |
| ☑️ Saved and read back | The change was saved, read back correctly by KDE's own config reader (or from the file), and undone. Nobody has watched the effect happen | 376 |
| 🔹 Ran | It ran and undid without errors, but nothing independent checked the result | 10 |
| ⬜ Not tested | The test machines lack the hardware or software for it | 6 |
| ❌ Fails | Known problem | 0 |

The desktop tests run in containers with no real screen, battery or touchpad. System settings run on a virtual machine, which rebuilds its boot files but is never restarted. **Nothing here has been tried on real hardware yet.** ⚠️ explains a risk first, 🛑 could stop your computer starting.

## Looks

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Global theme**<br>`global-theme` | Switch the whole look in one go: colours, icons, cursor and window style | Theme | ☑️ Saved and read back |
| **Automatic dark mode**<br>`auto-dark-mode` | Follow the sun: a light theme by day and a dark one by night | Switch themes automatically, Daytime theme, Night-time theme, Wait until I'm away from the computer, Time away before switching | ☑️ Saved and read back (5) |
| **Colour scheme**<br>`color-scheme` | Colours for windows, buttons, text and selections | Scheme | ☑️ Saved and read back |
| **Accent colour**<br>`accent-color` | The highlight colour for buttons, selections and sliders | Colour, Pick it from my wallpaper | ☑️ Saved and read back (2) |
| **Plasma style**<br>`plasma-style` | How panels, widgets and the launcher are drawn | Style | ☑️ Saved and read back |
| **App controls**<br>`app-style` | Animation, scrollbars and menus inside apps that use the Breeze style | Menu opacity, Animate controls, Centre tabs, Scrollbar buttons at the top, Scrollbar buttons at the bottom, Drag windows by, Underline keyboard letters in menus, Draw lines in tree lists | ☑️ Saved and read back (8) |
| **Toolbar and menu icons**<br>`toolbars-and-icons` | Show icons, text or both in toolbars, buttons and menus | Main toolbar, Other toolbars, Icons on buttons, Icons in menus | ☑️ Saved and read back (4) |
| **Icon theme**<br>`icon-theme` | Icons for apps, folders and buttons | Theme | ☑️ Saved and read back |
| **Mouse cursor**<br>`cursor-theme` | The pointer's design and size | Theme, Size | ☑️ Saved and read back (2) |
| **App launch feedback**<br>`launch-feedback` | The bouncing icon beside the cursor while an app starts | Show beside the cursor, Bounce the icon, Stop after, Also show in the task bar | ☑️ Saved and read back (4) |
| **System fonts**<br>`fonts` | Typeface and size for each part of the desktop | General, Fixed width, Small text, Toolbars, Menus, Window titles | ☑️ Saved and read back (6) |
| **Font smoothing**<br>`font-rendering` | How sharp or soft text looks on your screen | Smooth edges, Hinting, Subpixel order, Subpixel colour filter | ✅ Live (4) |
| **System sounds**<br>`sounds` | Sounds for alerts, logging in and volume changes | Play sounds, Sound theme | ☑️ Saved and read back (2) |

## Windows

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Title bar style**<br>`window-decoration` | The design of window title bars and frames | Design, Use the design's own border size, Border size | ☑️ Saved and read back (3) |
| **Title bar buttons**<br>`titlebar-buttons` | Choose which buttons appear, on which side and in what order | Left side, Right side, Double-click the menu button to close, Show button names on hover | ☑️ Saved and read back (4) |
| **Breeze title bar details**<br>`breeze-titlebar` | Button size, title position, corners and outline for Breeze windows | Title position, Button size, Round the bottom corners, Draw a thin outline, Always show a circle around Close, Shade the title bar | ☑️ Saved and read back (6) |
| **Window shadows**<br>`window-shadows` | Size, strength and colour of the shadow around windows | Size, Strength, Colour | ☑️ Saved and read back (3) |
| **Maximised windows**<br>`maximized-windows` | Hide title bars when maximised, and choose what each click on Maximise does | Hide the title bar when maximised, Keep side borders when maximised, Left click, Middle click, Right click | ☑️ Saved and read back (5) |
| **Title bar clicks**<br>`titlebar-actions` | What double-clicking, scrolling and right-clicking a title bar does | Double-click, Scroll, Left click on the active window, Middle click on the active window, Right click on the active window | ☑️ Saved and read back (5) |
| **Move windows from anywhere**<br>`window-drag-key` | Hold a key and drag any part of a window to move or resize it | Key to hold, Left button, Middle button, Right button, Scroll wheel | ☑️ Saved and read back (5) |
| **Window focus**<br>`window-focus` | Click to focus, or have focus follow the mouse | Focus windows by, Delay when pointing, Clicking brings a window forward, Pointing brings a window forward, Delay before bringing forward, Stop new windows grabbing focus, Each screen keeps its own focus | ☑️ Saved and read back (7) |
| **New window position**<br>`window-placement` | Where new windows open, and whether apps remember their place | Open new windows, Let KDE apps remember their position, Opening a window on another desktop | ☑️ Saved and read back (3) |
| **Magnetic edges**<br>`window-snapping` | How strongly windows stick to screen edges and to each other | Screen edges, Other windows, Centre of the screen, Only when windows overlap | ☑️ Saved and read back (4) |
| **Drag to tile**<br>`edge-tiling` | Drag windows to a screen edge to maximise or tile them | Drag to the top to maximise, Drag to the sides to tile, Quarter-tile area at each corner | ☑️ Saved and read back (3) |
| **Alt+Tab switcher**<br>`alt-tab` | Layout, order and which windows appear | Layout, Show the switcher, Preview the chosen window, Wait before showing, Order, Windows from, Screens, Minimised windows, One entry per app | ☑️ Saved and read back (9) |
| **Virtual desktops**<br>`virtual-desktops` | Wrap around, separate desktops per screen and an on-screen indicator | Go from the last back to the first, Each screen switches on its own, Show an indicator when switching, Indicator stays for, Indicator shows only the name | ☑️ Saved and read back (5) |
| **Picture-in-picture**<br>`picture-in-picture` | Where floating video windows sit | Corner, Gap from the edge | ☑️ Saved and read back (2) |
| **Frozen apps**<br>`frozen-apps` | How long to wait before offering to close an app that stopped responding | Wait for, Fade frozen windows to grey | ✅ Live (1)<br>☑️ Saved and read back (1) |

## Effects

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Animation speed**<br>`animation-speed` | Make the whole desktop snappier, slower or instant | Animation length | ☑️ Saved and read back |
| **Opening and closing windows**<br>`open-close-animation` | Scale, fade or glide windows as they open and close | Animation, Scale: starting size, Scale: ending size, Glide: opening tilt, Glide: closing tilt | ✅ Live (1)<br>☑️ Saved and read back (4) |
| **Minimising windows**<br>`minimize-animation` | Squash windows down or pour them into the task bar like a genie | Animation, Magic lamp: length | ✅ Live (1)<br>☑️ Saved and read back (1) |
| **Switching desktops**<br>`desktop-switch-animation` | Slide or fade between virtual desktops | Animation, Slide: gap between desktops, sideways, Slide: gap between desktops, up and down, Slide: move the wallpaper too | ✅ Live (1)<br>☑️ Saved and read back (3) |
| **Blur**<br>`blur` | Frosted glass behind see-through panels, menus and windows | Blur the background, Strength, Grain, Colour intensity | ✅ Live (1)<br>☑️ Saved and read back (3) |
| **Wobbly windows**<br>`wobbly-windows` | Windows bend like jelly when you move them | Wobble, Amount, When moving, When resizing, Use my own physics, Stiffness, Drag | ✅ Live (1)<br>☑️ Saved and read back (6) |
| **See-through windows**<br>`window-transparency` | Fade inactive windows, dialogs, menus or windows being moved | Make windows see-through, While moving, Inactive windows, Dialogs, Menus | ✅ Live (1)<br>☑️ Saved and read back (4) |
| **Dim inactive windows**<br>`dim-inactive` | Darken everything except the window you're using | Dim other windows, How dark, Dim panels too, Dim the desktop too, Dim windows kept above others, Keep all windows of the same app bright | ✅ Live (1)<br>☑️ Saved and read back (5) |
| **Shatter on close**<br>`fall-apart` | Closed windows break into pieces | Shatter closing windows, Piece size | ✅ Live (1)<br>☑️ Saved and read back (1) |
| **Sliding dialogs**<br>`sheet` | Dialogs drop out of their parent window like a sheet of paper | Slide dialogs in, Length | ✅ Live (1)<br>☑️ Saved and read back (1) |
| **Shake to find the cursor**<br>`shake-cursor` | Wiggle the mouse to make the cursor grow | Grow when shaken, Grows by, Shaking needed | ✅ Live (1)<br>☑️ Saved and read back (2) |
| **Hide the cursor**<br>`hide-cursor` | Hide the pointer while typing or when it's not moving | Hide automatically, After being still for, While typing | ✅ Live (1)<br>☑️ Saved and read back (2) |
| **Cursor locator**<br>`track-mouse` | Hold keys to show circles around the pointer | Show circles, Hold Meta, Hold Ctrl, Hold Alt, Hold Shift | ✅ Live (1)<br>☑️ Saved and read back (4) |
| **Click rings**<br>`click-rings` | Show coloured rings when you click, for screencasts and teaching | Show rings, Left click colour, Middle click colour, Right click colour, Ring size, Number of rings, Name the button | ✅ Live (1)<br>☑️ Saved and read back (6) |
| **Draw on the screen**<br>`screen-drawing` | Hold keys and move the mouse to scribble over anything | Allow drawing, Pen colour, Pen width | ✅ Live (1)<br>☑️ Saved and read back (2) |
| **Overview**<br>`overview` | What the all-windows view shows, and which corner opens it | Open from, Leave out minimised windows, Searching filters windows, Arrange windows neatly in the grid | ☑️ Saved and read back (4) |
| **Hot corners**<br>`hot-corners` | Push the mouse into a corner or edge to do something | Top left, Top right, Bottom left, Bottom right, Hold the mouse there for, Wait before it works again, Keep working over full-screen apps | ☑️ Saved and read back (7) |
| **Sticky screen edges**<br>`edge-barrier` | Resistance when the mouse crosses between monitors | Resistance, Block crossing at corners | ☑️ Saved and read back (2) |
| **Screen zoom**<br>`zoom` | Magnify the screen with Meta and the plus key | Allow zooming, Each step zooms by, Follow the mouse, Follow the text cursor | ✅ Live (1)<br>☑️ Saved and read back (3) |
| **Colour vision**<br>`color-correction` | Adjust colours for red-green or blue-yellow colour blindness | Correct colours, Type, Strength | ✅ Live (1)<br>☑️ Saved and read back (2) |

## Panels and widgets

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Panel size and position**<br>`panel-shape` | Edge, thickness, length and floating style, for each panel | Screen edge, Thickness, Float above the edge, Length, Alignment | ✅ Live (5) |
| **Panel hiding and transparency**<br>`panel-visibility` | Hide panels automatically and choose when they're see-through | Visibility, Transparency | ✅ Live (2) |
| **Task bar layout**<br>`taskbar-look` | Rows, button width, icon spacing and what hovering shows | Most rows, Space between icons, Fill the free space on the panel, Button width with text, Show window previews on hover, Hide other windows while hovering a preview, Mark apps that are playing sound | ✅ Live (6)<br>⬜ Not tested (1)<br><sub>You don't have this on your desktop or panels</sub> |
| **Task bar behaviour**<br>`taskbar-behavior` | Grouping, sorting, clicks and which windows are listed | Group windows, Clicking a group, Sort, Clicking the active app minimises it, Middle click, Scroll wheel, Only windows on this screen, Only windows on this desktop, Only minimised windows | ✅ Live (9) |
| **App launcher**<br>`launcher` | Icon, label, layout and buttons of the main menu | Icon, Text beside the icon, Show favourites as, Show other apps as, Always sort apps by name, Compact list, Put the sidebar on the other side, Buttons along the bottom, Name those buttons, Switch category on hover, Mark newly installed apps | ✅ Live (11) |
| **Panel clock**<br>`clock` | Time and date format, seconds, font and week numbers | Hours, Show seconds, Show the date, Date position, Date format, My own date format, Size the text automatically, Font, Text size, Bold, Week numbers in the calendar | ✅ Live (11) |
| **System tray**<br>`system-tray` | Icon size and spacing, and whether to show everything | Always show every icon, Space between icons, Grow icons with the panel | ✅ Live (3) |
| **Desktop pager**<br>`pager` | The panel widget that shows your virtual desktops | Label desktops with, Show window outlines, Show app icons, Clicking the current desktop, Wrap around when scrolling | ✅ Live (5) |
| **Tooltips and pop-up indicators**<br>`tooltips-osd` | Hover delay, and the volume and brightness pop-up | Tooltip delay, Show volume and brightness changes, Show keyboard layout changes | ☑️ Saved and read back (3) |

## Desktop

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Wallpaper**<br>`wallpaper` | Choose a picture and how it fills the screen | Picture, Fit, Blur the empty space, Colour behind it | ✅ Live (4) |
| **Wallpaper slideshow**<br>`wallpaper-slideshow` | Change the wallpaper on a timer from your own folders | Wallpaper type, Folder, Change every, Order | ✅ Live (4) |
| **Desktop icons**<br>`desktop-icons` | Size, order and layout of files on the desktop | Icon size, Arrange in, Start from, Sort by, Folders first, Lock in place, Preview pictures and documents, Lines of text, Show details on hover | ✅ Live (9) |
| **Night light**<br>`night-light` | Warmer colours in the evening to rest your eyes | Use night light, When, Night colour temperature, Day colour temperature | ☑️ Saved and read back (4) |
| **Sunrise and sunset**<br>`sunset-times` | Tell Plasma when day and night begin, for night light and automatic themes | Work it out from, Find my location automatically, Latitude, Longitude, Change over | ☑️ Saved and read back (5) |
| **Notifications**<br>`notifications` | Where pop-ups appear and how long they stay | Position, Stay for, Show unimportant ones, Keep unimportant ones in the history, Show counts in the task bar, Show file copy progress, Keep progress visible until done | ☑️ Saved and read back (7) |
| **Do not disturb**<br>`do-not-disturb` | Silence notifications during games, films and screen sharing | While an app is full screen, While sharing my screen, While screens are mirrored, Still show urgent ones, Mute notification sounds all the time | ☑️ Saved and read back (5) |
| **KRunner search bar**<br>`krunner` | Position and memory of the Alt+Space search bar | Show it in the middle of the screen, Past searches, Keep the last search when reopening | ☑️ Saved and read back (3) |

## Mouse and keyboard

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Mouse**<br>`mouse` | Speed, acceleration, scrolling direction and left-handed mode | Pointer speed, Acceleration, Scroll like a phone, Scroll speed, Left-handed, Press left and right together for middle click | ☑️ Saved and read back (6) |
| **Touchpad**<br>`touchpad` | Tapping, dragging, scrolling and ignoring your palm while typing | Tap to click, Tap and drag, Keep dragging after lifting a finger, Ignore while typing, Scroll like a phone, Pointer speed, Right click by, Turn off when a mouse is plugged in | ☑️ Saved and read back (8) |
| **Clicking and scrolling**<br>`clicking` | Single or double click to open, double-click speed and smooth scrolling | Open files with one click, Double-click speed, Smooth scrolling, Clicking a scrollbar, Dropping files in a folder, Text cursor blinking | ☑️ Saved and read back (6) |
| **Middle-click paste**<br>`middle-click-paste` | Paste selected text with the middle mouse button | Paste with the middle button | ☑️ Saved and read back |
| **Key repeat**<br>`key-repeat` | What holding a key does, how soon and how fast | Holding a key, Starts after, Speed, Num Lock at login | ☑️ Saved and read back (4) |
| **Caps Lock and special keys**<br>`special-keys` | Turn Caps Lock into something useful, and add a Compose key | Caps Lock acts as, Compose key, Switch layouts with | ☑️ Saved and read back (3) |
| **Sticky keys**<br>`sticky-keys` | Press Shift, Ctrl and Alt one at a time instead of holding them | Use sticky keys, Press twice to lock, Turn off when two keys are pressed together, Beep on each press | ☑️ Saved and read back (4) |
| **Slow and bounce keys**<br>`typing-filters` | Ignore brief or repeated key presses made by accident | Ignore brief presses, Hold a key for at least, Ignore quick repeats, Wait between presses | ☑️ Saved and read back (4) |
| **Mouse keys**<br>`mouse-keys` | Move the pointer with the number pad | Use the number pad as a mouse, Top speed, Steps to reach it | ☑️ Saved and read back (3) |
| **Visual bell**<br>`visual-bell` | Flash the screen instead of beeping | Play the system beep, Flash the screen, Flash by inverting colours, Flash colour, Flash for | ☑️ Saved and read back (5) |

## Shortcuts

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Window shortcuts**<br>`window-shortcuts` | Close, maximise, minimise and other window keys | Close, Maximise, Minimise, Full screen, Keep above others, Show or hide the title bar, Move to the centre, Force an app to close | ✅ Live (8) |
| **Tiling shortcuts**<br>`tiling-shortcuts` | Send windows to halves and quarters of the screen | Left half, Right half, Top half, Bottom half, Top left quarter, Top right quarter, Bottom left quarter, Bottom right quarter | ✅ Live (8) |
| **Desktop and overview shortcuts**<br>`desktop-shortcuts` | Overview, showing the desktop and moving between virtual desktops | Overview, Desktop grid, Show the desktop, Desktop to the left, Desktop to the right, Take the window one desktop left, Take the window one desktop right, Move the window to the next screen | ✅ Live (8) |
| **Lock and log out shortcuts**<br>`session-shortcuts` | Keys for locking the screen and the log-out screen | Lock the screen, Log-out screen | ✅ Live (2) |

## Terminal and shell

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Konsole colours and font**<br>`konsole-look` | Colour scheme, font and line spacing | Colour scheme, Font, Extra space between lines, Show bold text in brighter colours, Dim when inactive | ☑️ Saved and read back (5) |
| **Konsole window**<br>`konsole-window` | Starting size, margins and title bar | Columns, Rows, Remember the last size instead, Margin around the text, Centre the text, Hide the title bar and frame | ☑️ Saved and read back (6) |
| **Konsole cursor**<br>`konsole-cursor` | Shape, blinking and colour of the text cursor | Shape, Blink, Use my own colour, Colour | ☑️ Saved and read back (4) |
| **Konsole scrollback**<br>`konsole-scrolling` | How much output is kept, and the scrollbar | Keep, Lines to keep, Scrollbar, Mark lines that just scrolled into view | ☑️ Saved and read back (4) |
| **Konsole copy and links**<br>`konsole-selection` | Copy on select, tidy pasted text and clickable links | Copy as soon as text is selected, Remove trailing spaces when copying, Keep colours when copying, Underline links on hover, Open links with a plain click, Ctrl+scroll changes the text size | ☑️ Saved and read back (6) |
| **Konsole tabs**<br>`konsole-tabs` | Tab bar position, new tab button and closing | Show the tab bar, Position, Show a New Tab button, New tabs open, Middle click closes a tab, Stretch tabs across the window | ☑️ Saved and read back (6) |
| **Shell prompt**<br>`prompt` | A clean, coloured prompt for bash, zsh and fish, with your Git branch | Style, Colour, Symbol, Show the Git branch, Show user and computer name, Show the time | ✅ Live (6) |
| **Command history**<br>`shell-history` | Remember more commands, skip duplicates and share between terminals | Commands to remember, Skip repeated commands, and any typed after a space, Share between open terminals, Record when each command ran | ✅ Live (4) |
| **Handy aliases**<br>`shell-aliases` | Short commands for listing files, safer deleting and Git | ll, la and l list files, Ask before rm, cp and mv overwrite or delete, gs, gd, gl and gc for Git, Colour grep, diff and ip | ✅ Live (4) |
| **Easier navigation**<br>`shell-navigation` | Jump up folders, skip typing cd and forgive typos | .. and ... go up one or two folders, Type a folder's name to enter it, Correct small typos in folder names, Tab completion ignores capitals, ** matches folders at any depth | ✅ Live (5) |
| **Default terminal editor**<br>`terminal-editor` | The editor Git and other command-line tools open | Editor, Editor when a window can open, Program for reading long text | ✅ Live (3) |

## Files and apps

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Default apps**<br>`default-apps` | Which apps open links, email, folders and text files | Web browser, Email, File manager, Text editor, Terminal | ☑️ Saved and read back (5) |
| **Dolphin icon view**<br>`dolphin-icons` | Icon and preview size, and how names wrap | Icon size, Preview size, Name width, Most lines per name | ☑️ Saved and read back (4) |
| **Dolphin details**<br>`dolphin-details` | Dates, folder sizes, permissions and sorting in lists | Sort names, Folder size shows, Relative dates such as "Yesterday", Permissions as, Expandable folders in the list, Select by clicking anywhere on a row | ☑️ Saved and read back (6) |
| **Dolphin window**<br>`dolphin-window` | Address bar, split view, tabs and status bar | Reopen last time's folders, Start with two panes, Type in the address bar, Show the full path in the address bar, Show the full path in the title, Status bar, Zoom slider in the status bar | ☑️ Saved and read back (7) |
| **Dolphin behaviour**<br>`dolphin-behavior` | Renaming, archives, tooltips and one view for every folder | Use one view style for all folders, Open archives as folders, Rename in place, Show details on hover, Show the + selection marker, Always show the filter bar | ☑️ Saved and read back (6) |
| **Dolphin right-click menu**<br>`dolphin-menu` | Choose what appears when you right-click files and folders | Copy to and Move to, Duplicate here, Copy location, Open terminal here, Open in new tab, Open in new window, Add to Places, Sort by | ☑️ Saved and read back (8) |
| **Dolphin confirmations**<br>`dolphin-confirm` | When Dolphin should double-check with you | Closing several tabs, Closing while a terminal command runs, Opening many folders at once, Changing a file's type by renaming | ☑️ Saved and read back (4) |
| **Removable drives**<br>`automount` | Open USB sticks and drives automatically | Mount drives automatically, When plugged in, At login, Even drives I've never used before | ☑️ Saved and read back (4) |

## Login and lock

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Login screen look** ⚠️<br>`sddm-theme` | Theme, cursor and Num Lock on the SDDM login screen | Theme, Cursor theme, Num Lock | ☑️ Saved and read back (3) |
| **Automatic login** ⚠️<br>`autologin` | Go straight to the desktop without typing a password | Log in as, Desktop session, Log in again after logging out | ☑️ Saved and read back (2)<br>⬜ Not tested (1)<br><sub>nothing else installed to switch to</sub> |
| **Login screen users**<br>`login-users` | Remember the last user and session on the login screen | Remember the last user, Remember the last session | ☑️ Saved and read back (2) |
| **Screen locking**<br>`lock-screen` | When the screen locks, and when it needs your password | Lock automatically, Lock after, Lock after sleeping, Unlock without a password for the first, Lock now to try it | ☑️ Saved and read back (4)<br>⬜ Not tested (1)<br><sub>would lock the test session</sub> |
| **Lock screen look**<br>`lock-wallpaper` | Picture, clock and media controls on the lock screen | Picture, Always show the clock, Show media controls | ☑️ Saved and read back (3) |
| **Login splash**<br>`splash-screen` | The picture shown while your desktop loads | Show a splash screen, Design, Show it now | ☑️ Saved and read back (2)<br>🔹 Ran (1) |
| **Logging out and back in**<br>`session` | Reopen your apps, and whether logging out asks first | When I log in, Ask before logging out, Apps never to reopen | ☑️ Saved and read back (3) |

## Boot

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **GRUB boot menu** 🛑<br>`grub-menu` | How long the menu shows and what it starts | Show the menu for, Menu, Start, Remember my last choice, Look for other systems such as Windows, Group older kernels in a submenu | ✅ Live (2)<br>☑️ Saved and read back (4) |
| **GRUB appearance** 🛑<br>`grub-look` | Screen resolution and background picture of the boot menu | Resolution, Background picture | ☑️ Saved and read back (2) |
| **Kernel options** 🛑<br>`kernel-options` | Extra settings passed to Linux when it starts | Options | ✅ Live |
| **Boot splash** 🛑<br>`boot-splash` | The Plymouth animation shown while Linux starts | Theme | ✅ Live |
| **systemd-boot menu** ⚠️<br>`systemd-boot` | How long the systemd-boot menu shows | Show the menu for | ⬜ Not tested<br><sub>Needs bootctl, which isn't installed</sub> |

## Power

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Screen dimming and turning off**<br>`screen-power` | Dim and switch off the screen when you're away | Dim when idle, Dim after, Turn off when idle, Turn off after, When locked, turn off after, Lock before turning off | ☑️ Saved and read back (6) |
| **Automatic sleep**<br>`sleep` | Sleep, hibernate or shut down after a while | When idle, After, Kind of sleep | ☑️ Saved and read back (3) |
| **Power button and lid**<br>`power-buttons` | What the power button and closing the laptop do | Power button, Closing the lid, Ignore the lid when a monitor is connected | ☑️ Saved and read back (3) |
| **Automatic power mode**<br>`auto-power-profile` | Pick performance or battery saving for each power state | Switch to | ☑️ Saved and read back |
| **Power mode now**<br>`power-profile` | Switch between battery saving and full performance | Mode | ⬜ Not tested<br><sub>powerprofilesctl failed: Failed to communicate with power-profiles-daemon: g-io-error-quark: Could not connect: No such </sub> |
| **Low battery**<br>`battery-levels` | When to warn you, and what happens when it's nearly empty | Low at, Critical at, At critical level, Mouse and headset low at, Pause music when sleeping | ☑️ Saved and read back (5) |
| **Battery charge limit**<br>`charge-limit` | Stop charging early to make a laptop battery last more years | Stop charging at | ⬜ Not tested<br><sub>This computer doesn't have /sys/class/power_supply/BAT0/charge_control_end_threshold</sub> |

## Performance

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **File search indexing**<br>`file-indexing` | Find files instantly, or save memory and battery by turning it off | Index my files, Only index names, not what's inside, Include hidden files | ☑️ Saved and read back (3) |
| **Memory and swap** ⚠️<br>`memory` | How eagerly Linux uses swap and keeps files cached | Swap eagerness, Cache clearing, Unsaved data before writing to disk | ✅ Live (3) |
| **Compressed swap** ⚠️<br>`zram` | Fit more into memory by compressing what isn't being used | Size, Compression | ✅ Live (2) |
| **Faster shutdown** ⚠️<br>`shutdown-time` | Don't wait so long for stuck services when shutting down | Wait for services to stop, Wait for services to start | ✅ Live (2) |
| **Background services** ⚠️<br>`services` | Turn off services for hardware you don't use | Bluetooth, Printing, Mobile broadband modems, Finding devices on the network | ✅ Live (4) |
| **SSD maintenance**<br>`ssd-trim` | Weekly trimming keeps SSDs fast | Trim every week, Trim now | ✅ Live (1)<br>🔹 Ran (1) |
| **Limits for games and code editors**<br>`watch-limits` | Raise limits that some games and editors run into | Files an app can watch, Memory areas per app | ✅ Live (2) |
| **Network speed** ⚠️<br>`network-speed` | Use a newer congestion control that copes better with busy connections | Method, Queueing | ✅ Live (2) |
| **Clean up**<br>`clean-up` | Clear caches that rebuild themselves | Clear file thumbnails, Clear Plasma's theme cache, Delete system logs older than two weeks | 🔹 Ran (3) |

## Privacy

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Recent files**<br>`recent-files` | Choose whether Plasma remembers what you open | Remember opened files, Keep for, Clear the list now | ☑️ Saved and read back (2)<br>🔹 Ran (1) |
| **Clipboard history**<br>`clipboard` | How much the clipboard remembers, and for how long | Keep the history after logging out, Items to remember, Selecting text also copies it, Clear the history now | ☑️ Saved and read back (3)<br>🔹 Ran (1) |
| **Usage reports to KDE**<br>`telemetry` | Whether Plasma sends anonymous statistics to KDE | Send | ☑️ Saved and read back |
| **Older apps and your keyboard**<br>`x11-snooping` | How much X11 apps can see of what you type in other windows | X11 apps can read, And mouse buttons, Let X11 apps control the mouse and keyboard without asking | ☑️ Saved and read back (3) |
| **Encrypted DNS** ⚠️<br>`secure-dns` | Hide which sites you look up from your network | Encrypt lookups, DNS server | ✅ Live (2) |
| **Wi-Fi privacy** ⚠️<br>`wifi-privacy` | Hide your device's real hardware address from networks | Address to use, Wi-Fi power saving | ☑️ Saved and read back (2) |
| **Crash dumps**<br>`crash-dumps` | Whether crashed apps leave a copy of their memory on disk | Keep crash dumps, Most space to use | ✅ Live (2) |
| **Kernel hardening** ⚠️<br>`kernel-hardening` | Hide kernel details and stop apps inspecting each other | Apps can inspect, Kernel messages need admin rights, Hide kernel addresses | ✅ Live (3) |

## System

| Tool | What it does | Options | Tested |
| --- | --- | --- | --- |
| **Computer name**<br>`hostname` | What this computer is called on your network | Name | ✅ Live |
| **Internet time**<br>`time-sync` | Keep the clock right automatically | Set the time from the internet | ✅ Live |
| **Regional formats**<br>`regional-formats` | Mix formats: for example British dates with American English | Dates and times, Numbers, Currency, Measurements, Paper size | ☑️ Saved and read back (5) |
| **Low disk space warning**<br>`disk-warning` | When to warn you that a drive is nearly full | Warn me, When less than this is free, Or less than | ☑️ Saved and read back (3) |
| **System logs**<br>`system-logs` | How much space logs may use and how long they're kept | Most space to use, Keep for, Store logs | ✅ Live (3) |
| **Emergency keys** ⚠️<br>`sysrq` | Let Alt+PrtSc rescue a completely frozen computer | Allow | ✅ Live |
| **App compatibility**<br>`app-compatibility` | Make apps from other desktops use KDE's file dialogs and Wayland | GTK apps use KDE's file dialogs, Firefox runs on Wayland, Electron apps run on | ✅ Live (3) |
| **Quick repairs**<br>`repair` | Fix a frozen panel, missing apps in the menu or missing fonts | Restart panels and desktop, Reload window manager settings, Rebuild the app menu, Rebuild the font list | ✅ Live (1)<br>🔹 Ran (3) |
