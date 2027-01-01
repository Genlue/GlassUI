from PIL import Image


def extent(path, cx, cy):
    im = Image.open(path).convert('RGB')
    w, h = im.size
    blue = lambda p: p[2] > 200 and p[0] < 120
    xs = [x for x in range(w) if blue(im.getpixel((x, cy)))]
    ys = [y for y in range(h) if blue(im.getpixel((cx, y)))]
    return (min(xs), max(xs), min(ys), max(ys)) if xs and ys else None


# png = 1200x700 for 960x560 dp -> 1.25 px per dp
for f in ['r8-icons-clip/_clip-probe.png', 'r8-icons-clip/_press-a.png']:
    print(f, extent(f, int(234 * 1.25), int(165.5 * 1.25)))
