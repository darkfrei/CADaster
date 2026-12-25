# Trying the previews of .cdg files in the Windows explorer

The module `cadaster_thumbs.dll` was written and linked on Linux. **It has never run on Windows.** These five steps show
whether it works.

1. Put `cadaster.exe` and `cadaster_thumbs.dll` of the same build into one folder, for example `C:\CADaster`. When the
   files came from the internet: right click on each, Properties, and if there is a box "Unblock", tick it.
2. Start CADaster, make any body (a rectangle, Extrude), then File > Save as, and give the name with the ending:
   `test.cdg`. Save it into a folder such as the Desktop.
3. File > Settings > Program: tick "show previews of .cdg in the explorer". (Typed: `files.thumbnails on`, then
   `files.thumbnails check`; every line of the answer should say `ok` or `there`.)
4. Open the folder of `test.cdg` in the explorer and choose View > Large icons. The file should show the grey body on
   white. If View has the option Folder options > View > "Always show icons, never thumbnails", it must be off.
5. Old icons are remembered by Windows. If the file still shows the program's icon: save a second file `test2.cdg` (a
   new name is not remembered), or sign out of Windows and in again.

To take it away: untick the box (`files.thumbnails off`). The explorer may keep the DLL loaded for a while: before you
replace it, switch off and sign out.

## What to send back if it fails

- what step 4 and 5 showed (the program's icon, a blank sheet, nothing);
- the answer of `files.thumbnails check` (also written into `work\start.log` beside the program);
- the file `%USERPROFILE%\AppData\LocalLow\cadaster-thumbnails.log`, or that there is none. "none" means Windows never
  loaded the module; "loaded" without "asked for" means it was loaded but not asked; a line "asked for ..." says what it
  answered;
- the version of Windows (Win+R, `winver`);
- `test.cdg` itself.
