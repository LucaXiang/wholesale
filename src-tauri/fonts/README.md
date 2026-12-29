# Receipt fonts

Both fonts come from the public [Google Fonts repository](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl). The desktop app bundles [SIL OFL 1.1 and both copyright notices](OFL.txt).

| File | Google Fonts original | Git blob | Static instance |
| --- | --- | --- | --- |
| NotoSans-Regular.ttf | ofl/notosans/NotoSans[wdth,wght].ttf | 75575046c015ff623a848096a15779867ba71453 | wdth 100, wght 400 |
| NotoSansSC-Regular.ttf | ofl/notosanssc/NotoSansSC[wght].ttf | fb0637bafbcd804fe32152370a1225990745b4bc | wght 400 |

The fonts retain the upstream character sets. To reproduce them with FontTools 4.60.2, place the two original variable fonts in a separate directory and run the following there.

```python
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

for family, axes in [
    ("NotoSans", {"wght": 400, "wdth": 100}),
    ("NotoSansSC", {"wght": 400}),
]:
    font = TTFont(f"{family}[{','.join(axes)}].ttf", recalcTimestamp=False)
    instance = instantiateVariableFont(font, axes, inplace=True)
    instance.recalcTimestamp = False
    instance.save(f"{family}-Regular.ttf")
```
