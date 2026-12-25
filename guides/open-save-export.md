# Open, save, export

*CADaster 0.0.89.*

You will save your project, open it again, write a STEP and an STL file, and open a STEP file. It takes about 10 minutes.

![The plate used on this page](open-save-export/01-result.png)

**Before you start:** make any part, for example the plate of [Your first part](first-part.md).

A **project file** keeps your work so that you can change it later. An **export** is a copy of the shape for another
program. **STEP** keeps exact surfaces (for other CAD programs and for workshops). **STL** is a shell of small flat
triangles (for 3D printing).

*These pictures were made without the Windows file window. The program then asks for a name or shows a list. On Windows
the usual Windows file window opens instead (not tried for this page).*

## Save the project

**1. Click the tab File (1), then Save as (2). Type `plate` and press Enter.**

![Save as with the name typed](open-save-export/02-save-as.png)

The file is `plate.cdf`, in the folder `projects` beside the program. The status line, above the model, says so.

![The status line after saving](open-save-export/03-saved.png)

**2. For the other kind of project file, click the small arrow of Save as (1), then Full file (.cdg). Type `plate` and
press Enter.**

![Full file (.cdg)](open-save-export/04-cdg.png)

| File | What is inside | Size for the plate | Use it |
|---|---|---|---|
| `.cdf` | the **recipe**: the list of your steps, as readable text | 0.3 KB | every day |
| `.cdg` | the recipe, the finished bodies and a small picture | 32 KB | large projects: opens without building them again |

## Open it

**3. Click Open (1), then the file in the list (2).**

![Open: the list of files](open-save-export/05-open.png)

An empty project becomes the file. A project that already has parts gets the file added to it; one **Z** (undo) takes it
away again. To get the file alone, click **New project** first.

## Write STEP and STL

**4. Click `Part.1` in the tree (1), then Save STEP (2).** The program writes `Part_1.step` into the folder `exports`
beside the program. It also writes `Part_1.txt`, the list of steps of the part.

![Save STEP](open-save-export/06-save-step.png)

**5. Click Save STL (2).** The program writes `Part_1.stl` there. The status line says how many triangles it has.

![Save STL](open-save-export/07-save-stl.png)

## Open a STEP file

**6. Put the file into the folder `import-step` beside the program.** For this page it was a copy of the STEP file,
named `plate.step`.

**7. Click Open STEP (1), then the file (2).**

![Open STEP and the list](open-save-export/08-open-step.png)

The part appears in the tree as `plate.1`.

![The opened STEP file](open-save-export/09-step-opened.png)

## A smaller STL

Two settings decide the size of an STL file. In this version you cannot change them in the Settings window. You change
them in a text file.

**8. Close the program. Open `settings\settings-modeling.lua` (beside the program) in a text editor. Find the block
`stl = {`, change the value, save the file and start the program again.**

- `chord_mm = 0.01` is how far the triangles may lie from the true surface. A larger number gives fewer triangles.
- `mesh = "regular"` gives even triangles. `"faces"` gives long thin ones and a smaller file.

Measured on the plate of 80 x 50 x 10, with **Save STL** after each change:

| `chord_mm` | `mesh` | Triangles | File |
|---|---|---|---|
| 0.01 (standard) | "regular" | 6560 | 328 KB |
| 0.05 | "regular" | 2412 | 121 KB |
| 0.01 | "faces" | 1314 | 66 KB |
| 0.05 | "faces" | 590 | 30 KB |

A solid twisted vase 180 high gave 12.9 MB as standard and 2.3 MB with `chord_mm = 0.05` (measured with commands).
For 3D printing, 0.05 mm is usually fine enough.

## If something goes wrong

- `! no STEP files in the folder import-step beside the program: put them there, or drag a file onto the window`: do
  step 6 first.
- `! set stl.chord_mm <value> is a word of scripts (--run) only; ...`: you typed the setting into the command line. Use
  the text file of step 8.

## The same as commands

For people who drive the program with a language model. These lines were run with `--run`.

```
rect from 0 0 to 80 50
extrude height 10
save file plate.cdg
step file plate.step row Part.1
set stl.chord_mm 0.05
stl file plate.stl row Part.1
step.open file "plate.step" name Copy
```

## Next

- [Making a vase](vase.md)
