import sys
from PIL import Image

path = sys.argv[1]
im = Image.open(path).convert('RGB')
w, h = im.size


def scan_row(y, x0, x1, step=2):
    out = []
    for x in range(x0, x1, step):
        out.append((x, im.getpixel((x, y))))
    return out


# y = 161 dp * 1.25 = 201 px : through the middle of the pressed scroll row
y = 201
print('row y=201, x 555..615:')
for x, p in scan_row(y, 555, 615, 3):
    print(x, p)
print('row y=201, x 1105..1160:')
for x, p in scan_row(y, 1105, 1160, 3):
    print(x, p)
# column through the center x = 682dp*1.25 = 852
x = 682 * 5 // 4
print('col x=852, y 150..190:')
for yy in range(150, 190, 2):
    print(yy, im.getpixel((x, yy)))
print('col x=852, y 228..252:')
for yy in range(228, 252, 2):
    print(yy, im.getpixel((x, yy)))
