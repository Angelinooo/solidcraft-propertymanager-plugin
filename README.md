# PropertyManager for SolidCraft

A community-made, SolidWorks-inspired sketch property panel for SolidCraft. Select sketch geometry to see related constraints and supported relations. Select a constraint icon to view the sketch's existing relations. The panel updates automatically with a Windows companion.

## Download and installation

Download [PropertyManager 0.3.4 for Windows](download/PropertyManager-SolidCraft-0.57-Windows.zip), extract the archive and follow its README.txt. Install the plugin ZIP through SolidCraft, enable its local agent connection, and start the companion. For automatic tab switching, dock PropertyManager and the model tree as tabs in the same section. If upgrading, disable the old companion before installing, then enable the new one.

## Features and limitations

- Displays selected sketch geometry and related constraints, and offers supported relations for the current selection.
- Selecting a constraint icon displays the sketch's existing relations, which can be selected and removed. A single click is sufficient; a separate double-click action is not implemented.
- Automatically updates as the selection changes. The companion pauses updates during a drag.
- Can switch between PropertyManager and the model tree when they share a tab section.
- Tested on Windows with SolidCraft 0.57. Other versions and operating systems are unverified. Common 2D cases are supported; not all relations or 3D sketches are covered.
- The Windows companion runs locally, can start at Windows sign-in, and uses SolidCraft's token-protected local control interface. The package includes a script to disable automatic startup.

The plugin and companion were exercised in an isolated SolidCraft 0.57 instance for selection, panel switching, relation application and undo, and constraint listing, deletion and undo. Physical mouse interaction and a Windows restart were not tested. Please test on a disposable sketch first.

## Source and third-party material

The plugin and companion sources are in [source](source/). The included SolidCraft interface definition is attributed in [THIRD-PARTY-NOTICE](source/THIRD-PARTY-NOTICE.txt), with its MIT license in [SOLIDCRAFT-LICENSE-MIT](source/SOLIDCRAFT-LICENSE-MIT.txt). The project-specific code is provided under the [PropertyManager license](LICENSE.txt), which permits personal and commercial use and sharing unmodified copies, but does not permit modifications or distribution of modified versions, except where applicable law provides otherwise.

This is an independent community project and is not an official SolidCraft plugin.
