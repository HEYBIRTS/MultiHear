"""Build all MultiHear brand exports from geometry.svg. Requires Pillow and Edge."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
BRAND = ROOT / "brand"
SIZES = (16, 24, 32, 48, 64, 96, 128, 144, 180, 192, 256, 512, 1024)
PATHS = {el.attrib["id"]: el.attrib["d"] for el in ET.parse(BRAND / "geometry.svg").getroot()}
METAL = {
    "rear": (90, ("#888f95", "#555e66", "#171c20")),
    "fold": (90, ("#14181b", "#727b84", "#f4f5f6")),
    "front": (132, ("#ffffff", "#e2e5e8", "#737d87")),
    "leg": (96, ("#879098", "#eff0f1", "#ffffff")),
    "bars": (90, ("#ffffff", "#e5e8eb", "#aeb6be")),
    "word": (90, ("#ffffff", "#eff0f1", "#c9ced3")),
}
GRAPHITE = {
    "rear": (80, ("#454c54", "#111214", "#626a74")),
    "fold": (90, ("#14171a", "#464e56", "#616970")),
    "front": (132, ("#16191d", "#373e45", "#646d77")),
    "leg": (96, ("#555d67", "#2c3239", "#181b1f")),
    "bars": (90, ("#343a41", "#252a30", "#16191d")),
    "word": (90, ("#16191d", "#333941", "#454c54")),
}


def svg(view, layers, palette=METAL, color=None, background="", outline=None):
    defs, paths, outlines = [], [], []
    for name in layers:
        if color:
            fill = color
        else:
            angle, colors = palette[name]
            axis = 'x1="0" y1="0" x2="0" y2="1"' if angle == 90 else (
                'x1="0" y1="0" x2="0.85" y2="1"' if angle > 100 else 'x1="0.22" y1="0" x2="0.75" y2="1"')
            stops = "".join(f'<stop offset="{i / 2:g}" stop-color="{c}"/>' for i, c in enumerate(colors))
            defs.append(f'<linearGradient id="{name}" {axis}>{stops}</linearGradient>')
            fill = f"url(#{name})"
        if outline and name in ("fold", "rear", "front", "leg", "bars"):
            outlines.append(f'<path d="{PATHS[name]}" stroke="{outline}" stroke-width="17" stroke-linejoin="round" fill="{outline}"/>')
        paths.append(f'<path d="{PATHS[name]}" fill="{fill}" fill-rule="evenodd"/>')
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view}"><defs>{"".join(defs)}</defs>{background}{"".join(outlines)}{"".join(paths)}</svg>\n'


def edge_render(edge, source, out, width, height, temp):
    html = temp / "render.html"
    html.write_text(f'<style>html,body{{margin:0;background:transparent}}img{{display:block}}</style><img width="{width}" height="{height}" src="{source.as_uri()}">', encoding="utf8")
    subprocess.run(["node", str(ROOT / "scripts/render-brand.cjs"), str(edge), str(html),
                    str(out), str(width), str(height)], check=True)


def copy(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, target)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--website-checkout", type=Path)
    parser.add_argument("--edge", type=Path, default=Path("C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"))
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    vectors, raster = BRAND / "svg", BRAND / "png"
    for directory in (vectors, raster):
        directory.mkdir(exist_ok=True)
    symbol = ("fold", "rear", "front", "leg", "bars")
    logo = (*symbol, "word")
    files = {}
    for suffix, palette in (("", METAL), ("-dark", METAL), ("-light", GRAPHITE)):
        files["logo"+suffix] = svg("310 255 1600 215", logo, palette)
        files["symbol"+suffix] = svg("310 255 420 215", symbol, palette)
    files["wordmark"] = svg("834 255 1076 183", ("word",))
    for tone in ("white", "black"):
        files[f"logo-monochrome-{tone}"] = svg("310 255 1600 215", logo, color=tone)
        files[f"tray-{tone}"] = svg("285 128 470 470", symbol, color=tone)
    files["tray-icon"] = svg("280 122 480 480", symbol, color="#f5f6f7", outline="#24272a")
    files["favicon"] = files["app-icon"] = svg(
        "271 112 498 498", symbol,
        background='<rect x="276" y="117" width="488" height="488" rx="109" fill="#17191c" stroke="#53585d" stroke-width="5"/>')
    for key, value in files.items():
        (vectors / f"multihear-{key}.svg").write_text(value, encoding="utf8")
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as name:
        temp = Path(name)
        edge_render(args.edge, vectors / "multihear-app-icon.svg", raster / "1024.png", 1024, 1024, temp)
        master = Image.open(raster / "1024.png").convert("RGBA")
        for size in SIZES[:-1]:
            master.resize((size,size),Image.Resampling.LANCZOS).save(raster / f"{size}.png", optimize=True)
        master.save(BRAND/"multihear.ico", sizes=[(n,n) for n in (16,24,32,48,64,96,128,256)])
        edge_render(args.edge, vectors/"multihear-tray-icon.svg", raster/"tray.png", 128,128,temp)
        for tone in ("white", "black"):
            edge_render(args.edge,vectors/f"multihear-tray-{tone}.svg",raster/f"tray-{tone}.png",96,96,temp)
        wide = temp/"logo.png"
        edge_render(args.edge, vectors/"multihear-logo.svg", wide, 920, 124, temp)
        wordmark = Image.open(wide).convert("RGBA")
        font = ImageFont.truetype(ROOT/"apps/setup/fonts/Inter-SemiBold.ttf", 42)
        for width,height,label,tag in (
            (1200,630,"web-en","Multiple devices. One headset."),
            (1200,630,"web-tr","Birden fazla cihaz. Tek kulaklık."),
            (1280,640,"github","Multiple devices. One headset."),
        ):
            card=Image.new("RGB",(width,height),"#111214")
            card.paste(wordmark,((width-920)//2, (height-124)//2-33),wordmark)
            ImageDraw.Draw(card).text((width/2,height/2+105),tag,anchor="mm",font=font,fill="#d5d9df")
            card.save(BRAND/f"social-{label}.png",optimize=True)
        if args.reference:
            original=Image.open(args.reference).convert("RGB").crop((310,255,1910,470))
            comparison=Image.new("RGB",(1000,390),"black")
            comparison.paste(original.resize((920,124),Image.Resampling.LANCZOS),(40,42))
            comparison.paste(wordmark,(40,227),wordmark)
            draw=ImageDraw.Draw(comparison)
            draw.text((40,18),"REFERENCE",fill="white")
            draw.text((40,201),"SVG",fill="white")
            comparison.save(BRAND/"reference-comparison.png", optimize=True)
    copy(vectors/"multihear-app-icon.svg",ROOT/"apps/desktop/public/multihear.svg")
    copy(BRAND/"multihear.ico",ROOT/"apps/desktop/src-tauri/icons/icon.ico")
    tray = Image.open(raster/"tray.png").convert("RGBA").resize((32,32), Image.Resampling.LANCZOS)
    (ROOT/"apps/desktop/src-tauri/icons/tray.rgba").write_bytes(tray.tobytes())
    for root in filter(None,(ROOT,args.website_checkout)):
        media=root/"website/public/media"
        copy(vectors/"multihear-app-icon.svg",media/"multihear.svg")
        for theme in ("light", "dark"):
            copy(vectors/f"multihear-logo-{theme}.svg",media/f"multihear-logo-{theme}.svg")
        copy(BRAND/"social-github.png",media/"multihear-social.png")
        copy(BRAND/"social-web-tr.png",media/"multihear-social-tr.png")
        for lang in ("en","tr"):
            copy(BRAND/f"social-web-{lang}.png",media/f"multihear-brand-2026-{lang}.png")
        copy(BRAND/"multihear.ico",media/"favicon.ico")
        copy(vectors/"multihear-favicon.svg",media/"favicon.svg")
        for size,label in ((180,"apple-touch-icon"),(192,"icon-192"),(512,"icon-512")):
            copy(raster/f"{size}.png",media/f"{label}.png")


if __name__ == "__main__":
    main()
