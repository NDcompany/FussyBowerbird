# Drawing it

Start every file like this:

```html
<!doctype html><html><head><meta charset="utf-8">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Paytone+One&display=block">
<style>*{margin:0;box-sizing:border-box}html,body{width:1200px;height:630px;overflow:clip}
:root{--ground:#8fd3d1;--ink:#3a2030;--paper:#fffbee}text{font-family:"Paytone One";fill:var(--ink)}</style></head>
<body><svg width="1200" height="630" viewBox="0 0 1200 630" style="position:absolute;inset:0">...</svg></body></html>
```

**Depth without effects.** A second, darker flat shape shifted 8 to 14 px is the shadow. A 4 to 6 px ink outline holds a drawing together. Use one or the other, not both.

**Same thing many times.** Draw it once in `<defs>` with an id, then `<use href="#id" x="" y=""/>`. For counts, write a short script in the page (`document.querySelector('#stack').innerHTML = Array.from({length: 14}, (_, i) => ...).join('')`). It runs before the picture is taken, and saves you typing forty shapes.

**Surfaces**, as `<pattern>` fills:
- lined paper: one 2 px line every 44 px; felt or card: short dashes at two angles; pegboard: one dot every 40 px
- corrugated metal: alternate 14 px stripes of two close colours; gingham: two 50% stripes crossed

**Edges.** Torn paper: a path with uneven 6 to 18 px steps. Stamps and tickets: circles in the ground colour along the edge. Cut paper letters: one `<g transform="translate() rotate()">` each, 2 to 6 degrees either way.

**Words.** One element per line. In SVG set `x`, `y` and `font-size`; big display type wants `letter-spacing` of -2 to -4 px. Words on a curve use `<textPath>`. Long names get a smaller size, never a squeeze. Rotate the group that holds both the sign and its words, not each alone.

**Faces follow the object**, for example:
- road and safety signs: Overpass, Barlow Condensed · tickets and posters: Anton, Alfa Slab One, Bevan
- receipts and terminals: VT323, Space Mono, Cutive Mono · handwriting: Caveat, Kalam, Homemade Apple
- packaging: Paytone One, Lilita One, Chango · labels and forms: Archivo Narrow, Libre Franklin · books: Playfair Display, Bodoni Moda

**Colour.** Take the ground from the object's real setting (a fridge door, a green baize, a brick wall), not from the brand. White is a fine ground.

**What the check tells you**

| Rule | Means | Usual fix |
|---|---|---|
| cut, edge | words leave the picture or sit too close to its side | move them in, 40 px of margin |
| spill | words leave the shape named in `data-in` | smaller size or a wider shape |
| covered | something later in the file hides them | move the words down the file |
| overlap | two lines touch | more space; check the longest line |
| crosses | the end of a line runs onto another colour | the shape is too short |
| contrast, small | hard to read on a card | darker ink, bigger type |
| font | the face did not load | check its name and weight in the link |
| repeat, colours, face | close to a past cover | change the ground colour or the face |
