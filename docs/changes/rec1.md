# rec1: which exact surfaces a mesh is made of (first stage: find and show)

## Changes
- Added: `mesh.surfaces`: every triangle of an STL mesh goes to a patch, and every patch is a plane, a cylinder, a cone, a sphere, a torus,
  or free. The answer: counts and shares of the area, the tolerance (measured from the mesh: the step its numbers were rounded to), the
  largest patches with their numbers.
- Added: the mesh in one colour for each kind, with a legend; the patch under the mouse says its kind and radius. Line "Exact surfaces of it
  (colours)" in the menu of a mesh, tab Surfaces in Part from a mesh. A mesh of more than 20000 triangles is looked through beside the window.
- Added: colours `colors.surface_plane|cylinder|cone|sphere|torus|free`; numbers `numbers.gui.display.surfaces_*`.

## Guide
See out/GUIDE-section.txt.

## Commands
| `mesh.surfaces [row <mesh> \| file "<path>"] [scale <factor>] [within <mm>] [bend <deg>]` | a question: which exact surfaces the triangles lie on; a mesh that is shown gets the colours |
| `mesh.surfaces off` | the colours go, a search that still runs is stopped |

`mesh:surfaces { row = "Boat.1", within = 0.01 }`
