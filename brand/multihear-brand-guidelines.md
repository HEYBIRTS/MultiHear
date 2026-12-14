# MultiHear marka kılavuzu / Brand guidelines

**MultiHear** is the product name in text. The supplied sans-serif **multihear** wordmark is artwork, with glyphs converted to editable paths. The symbol is the folded metal M with two vertical audio bars. The transparent horizontal lockup is the primary identity.

**MultiHear** ürün adıdır. Görseldeki küçük harfli **multihear** yazısı düzenlenebilir vektör yollardan oluşur. Katlanmış metal M ve iki dikey ses çubuğu sembolü oluşturur. Şeffaf yatay logo birincil marka varlığıdır.

| Yüzey / Surface | Varlık / Asset |
|---|---|
| Koyu zemin / Dark surface | Silver logo or symbol / Gümüş logo veya sembol |
| Açık zemin / Light surface | Graphite logo or symbol / Grafit logo veya sembol |
| Tek renk / Single ink | White or black logo / Beyaz veya siyah logo |
| EXE, kısayol ve favicon / EXE, shortcuts and favicon | Graphite rounded tile / Grafit köşeli kare |
| Windows tepsisi / Windows tray | Open, outlined white silhouette / Grafit konturlu beyaz silüet |
| Sosyal paylaşım / Social sharing | 1200 × 630 EN/TR website cards, 1280 × 640 GitHub card |

Reserve one audio-bar width of clear space on all sides of the lockup. Use a minimum width of 100 CSS pixels for the horizontal lockup, 24 pixels for the standalone symbol and 16 pixels for the app tile or tray icon. Keep the original aspect ratio. Use the white and black tray variants when the surface color is known.

Yatay logo çevresinde en az bir ses çubuğu genişliğinde boşluk bırakın. Yatay logoyu 100 CSS pikselin, bağımsız sembolü 24 pikselin, uygulama ve tepsi simgelerini 16 pikselin altında kullanmayın. Oranları koruyun. Zemin rengi biliniyorsa beyaz veya siyah tepsi varyantı kullanılabilir.

The metal gradients use different stop sequences for the folded surfaces. The front ribbon uses #FFFFFF, #E2E5E8 and #737D87. The return fold uses #14181B, #727B84 and #F4F5F6. The wordmark uses #FFFFFF, #EFF0F1 and #C9CED3. Core neutral tokens and the complete gradient stops live in [tokens.css](tokens.css) and [the generator](../scripts/build-brand.py). Inter is the UI and caption typeface. The vector wordmark has no font dependency.

Ön şeridin durakları #FFFFFF, #E2E5E8 ve #737D87, geri dönen kıvrımın durakları #14181B, #727B84 ve #F4F5F6, yazının durakları #FFFFFF, #EFF0F1 ve #C9CED3'tür. Renk değişkenleri [tokens.css](tokens.css) dosyasında, tüm geçiş durakları [üretim betiğinde](../scripts/build-brand.py) tanımlıdır. Arayüz ve açıklamalarda Inter kullanılır.

Keep the bars, fold and spacing together. Avoid stretching, recoloring, outlines on the primary mark, extra icons, or glow. Use accurate product screenshots and approved product claims in promotional layouts.

Çubukları, kıvrımı ve aralıkları birlikte koruyun. Logoyu esnetmekten, yeniden renklendirmekten, ana logoya kontur, yeni simge veya parlama eklemekten kaçının. Tanıtımda gerçek ürün görüntülerini ve doğrulanmış özellikleri kullanın.

## Regenerate / Yeniden üretim

Edit [geometry.svg](geometry.svg) for the shared paths. Install Pillow and Playwright in a local tooling environment, make the Playwright module available to Node (or point PLAYWRIGHT_MODULE to it), then run the command below. SVG and raster exports are generated. The reference image is optional and is only used for the side-by-side review.

~~~
python scripts/build-brand.py --website-checkout PATH_TO_WEBSITE_CHECKOUT
~~~
