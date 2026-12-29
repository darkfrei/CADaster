# Tracks and wheels

Russian version: [README.ru.md](README.ru.md).

One file, [tracks.cdc](tracks.cdc), makes the links of a crawler track, the toothed wheels that drive it, and a
closed track round two wheels. It began as a printed toy track and grew into a generator.

![a track round two wheels](track.png)

## How to use it

Open `tracks.cdc` in CADaster (File > Open). The panel Parameters lists the numbers below; another value and
Enter builds the model again, in about a second. Or from the command line:

```
cadaster --open tracks.cdc --param pitch=16 --param teeth=7 --param teeth2=10 --param distance=110 --run "stepall file track.step"
cadaster --open tracks.cdc --param what=link  --param pitch=20 --param width=24 --run "stlall file link.stl"
cadaster --open tracks.cdc --param what=wheel --param teeth=9 --run "stlall file wheel.stl"
```

![the window with the panel Parameters](parameters.png)

| Parameter | In the file | What it is |
|---|---|---|
| `what` | `"track"` | `"track"`: two wheels and the track; `"link"`: one link; `"wheel"`: one wheel |
| `pitch` | 12 | from pin to pin of a link, mm; 12, 16, 20 or any number; at least 11 |
| `width` | 14 | width of the track, mm; at least 9 |
| `teeth` | 8 | teeth of the first wheel; a whole number, at least 5 |
| `teeth2` | 0 | teeth of the second wheel; a whole number; 0: as the first |
| `diameter` | 0 | instead of `teeth`: the wanted diameter over the pins of the first wheel; the nearest wheel is made |
| `links` | 0 | links of the track; 0: as many as come nearest to `distance` |
| `distance` | 80 | wanted distance between the two axles, mm (used when `links` is 0) |
| `bore` | 5 | hole for the axle, diameter |
| `hub` | true | a hub on one side of a wheel; it stands out past the track, towards the hull of the vehicle |
| `hub_past` | 1 | by how much the hub stands out past the side of the track |

`what` is picked from a list: `track`, `link`, `wheel`. A value that is not in the list or outside the limits is refused
with what it may be.

The answer of the code says what it made: the number of links and how they lie, the diameters of the wheels, and
the exact distance between the axles.

**About the diameter of a wheel.** It goes in steps: one tooth more adds the pitch divided by pi to the diameter,
3.8 mm at a pitch of 12 and 6.4 mm at a pitch of 20. A wheel of n teeth has its pins on the diameter
pitch / sin(180 / n).

**About the distance.** A track has a whole number of links, so it closes only at certain distances between the
axles. Give the number of links and read the distance, or give a wanted distance and get the nearest one.

## The parts

![links of pitch 12, 16 and 20, and a wide one](links.png)

**The link.** A plate, a fork with two ears at one end, a tongue at the other. A pin through the ears and the
tongue of the next link joins them. The ears run on under the plate as side walls: they stand beside the wheel and
hold the track on it. The pin holes are the same at every pitch and width: 1.8 mm in the ears, 2.0 mm in the
tongue, with a roof of two slopes so that they print lying; a pin of 1.75 mm fits, for example a piece of filament.
Between a wall and the wheel there is 0.2 mm of play on each side, and the lower rims of the walls are sloped by
0.6 mm, as are the rims of the wheel: a link that arrives up to 1.4 mm beside its place still slides into it.

![wheels of 6, 9 and 12 teeth](wheels.png)

**The wheel.** As wide as the tongue of a link. A tooth is the same on both sides, so the wheel drives both ways
and has no left or right. Each tooth meets the round ends of two tongues near their widest place and pushes almost
straight along the track. The hub stands out past the side of the track, so the links do not rub on the hull.

![the same track from above](track-from-above.png)

## Printing

No supports are needed. A link lies on the back of its plate. A wheel lies on its flat side, the hub up.

## What was checked, and what was not

Checked by geometry, with a second, independent geometry kernel on the files the program writes, for seven sets
(pitch 12, 16 and 20; width 10, 14 and 20; wheels of 6 to 12 teeth, equal and unequal): every link against every
wheel and against its neighbours. Nothing runs into anything; the smallest gap is the 0.2 mm of play. A link that
meets or leaves a wheel was turned through its whole way in steps: free. Pushed sideways by 0.1 mm the track is
free, by 0.5 mm it stands against the wheel. Two links bend 94 degrees towards the wheels and 13 degrees backwards.

Not checked: a print of this version of the link and of the wheels, a load, wear. The play of 0.2 mm suits a
well-tuned printer; on another one it may want to be larger.

Not made by this generator: idlers and road wheels, the sag of a slack track, more than two wheels. A road wheel
can be a plain disc as wide as the tongue; the walls guide it too.
