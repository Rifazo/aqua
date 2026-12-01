# Renders a Matrix-style title banner: text formed out of glowing code over dim digital rain.
# Same visual language as scripts/make-avatar.ps1.
# Usage: powershell -File scripts/make-banner.ps1 -Text "Install" -Out install.png [-Kind hero|section|sub] [-Seed 3]
param(
  [Parameter(Mandatory)][string]$Text,
  [Parameter(Mandatory)][string]$Out,
  [ValidateSet('hero', 'section', 'sub')][string]$Kind = 'section',
  [int]$Seed = 3,
  [string]$Tagline = ''
)
Add-Type -AssemblyName System.Drawing
$rng = New-Object System.Random $Seed
$glyphs = (0xFF66..0xFF9D | ForEach-Object { [char]$_ }) + ('0123456789'.ToCharArray())
function Col($a, $r, $g, $b) { [System.Drawing.Color]::FromArgb([int][math]::Max(0, [math]::Min(255, $a)), $r, $g, $b) }

$W = 1280
switch ($Kind) {
  'hero'    { $H = 400; $textH = 190; $tracking = 0.32; $rainCell = 22; $lcell = 12 }
  'section' { $H = 200; $textH = 86;  $tracking = 0.16; $rainCell = 18; $lcell = 8 }
  'sub'     { $H = 128; $textH = 52;  $tracking = 0.12; $rainCell = 14; $lcell = 6 }
}
$label = $Text.ToUpperInvariant()

# ---- 1. text mask: letter by letter, with tracking ----
$family = if ((New-Object System.Drawing.Text.InstalledFontCollection).Families.Name -contains 'Bahnschrift') { 'Bahnschrift' } else { 'Segoe UI' }
$ff = New-Object System.Drawing.FontFamily $family
$em = 400
$path = New-Object System.Drawing.Drawing2D.GraphicsPath
$path.FillMode = 'Winding'   # variable fonts overlap contours; Alternate mode would punch holes
$capRef = New-Object System.Drawing.Drawing2D.GraphicsPath
$capRef.AddString('H', $ff, 1, $em, (New-Object System.Drawing.PointF 0, 0), [System.Drawing.StringFormat]::GenericTypographic)
$capH = $capRef.GetBounds().Height
$x = 0.0
foreach ($ch in $label.ToCharArray()) {
  if ($ch -eq ' ') { $x += $em * 0.55; continue }
  $p = New-Object System.Drawing.Drawing2D.GraphicsPath
  $p.FillMode = 'Winding'
  $p.AddString([string]$ch, $ff, 1, $em, (New-Object System.Drawing.PointF 0, 0), [System.Drawing.StringFormat]::GenericTypographic)
  $bb = $p.GetBounds()
  $mm = New-Object System.Drawing.Drawing2D.Matrix; $mm.Translate([float]($x - $bb.X), 0)
  $p.Transform($mm); $path.AddPath($p, $false)
  $x += $bb.Width + $em * $tracking
}
$bnd = $path.GetBounds()
$scale = $textH / $capH
$maxW = $W * 0.86
if ($bnd.Width * $scale -gt $maxW) { $scale = $maxW / $bnd.Width }
$m = New-Object System.Drawing.Drawing2D.Matrix
$cy = if ($Tagline) { $H * 0.44 } else { $H / 2 }
$m.Translate([float]($W / 2), [float]$cy); $m.Scale([float]$scale, [float]$scale)
$m.Translate([float](-$bnd.X - $bnd.Width / 2), [float](-$bnd.Y - $bnd.Height / 2))
$path.Transform($m)

$mask = New-Object System.Drawing.Bitmap $W, $H
$gm = [System.Drawing.Graphics]::FromImage($mask); $gm.SmoothingMode = 'AntiAlias'; $gm.Clear([System.Drawing.Color]::Black)
$gm.FillPath([System.Drawing.Brushes]::White, $path); $gm.Dispose()
function Inside([int]$px, [int]$py) { if ($px -lt 0 -or $py -lt 0 -or $px -ge $W -or $py -ge $H) { return 0 }; $mask.GetPixel($px, $py).R / 255.0 }

# ---- 2. canvas ----
$bmp = New-Object System.Drawing.Bitmap $W, $H
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = 'AntiAlias'; $g.TextRenderingHint = 'AntiAliasGridFit'; $g.InterpolationMode = 'HighQualityBicubic'
$g.Clear((Col 255 2 6 3))
function Blur([System.Drawing.Bitmap]$src, [int]$factor) {
  $small = New-Object System.Drawing.Bitmap ([int][math]::Max(1, $src.Width / $factor)), ([int][math]::Max(1, $src.Height / $factor))
  $gs = [System.Drawing.Graphics]::FromImage($small); $gs.InterpolationMode = 'HighQualityBicubic'
  $gs.DrawImage($src, 0, 0, $small.Width, $small.Height); $gs.Dispose()
  $big = New-Object System.Drawing.Bitmap $src.Width, $src.Height
  $gb = [System.Drawing.Graphics]::FromImage($big); $gb.InterpolationMode = 'HighQualityBicubic'
  $gb.DrawImage($small, 0, 0, $big.Width, $big.Height); $gb.Dispose(); $small.Dispose(); $big
}
function Overlay([System.Drawing.Bitmap]$img, [double]$alpha) {
  $ia = New-Object System.Drawing.Imaging.ImageAttributes
  $cm = New-Object System.Drawing.Imaging.ColorMatrix; $cm.Matrix33 = [float]$alpha; $ia.SetColorMatrix($cm)
  $g.DrawImage($img, (New-Object System.Drawing.Rectangle 0, 0, $W, $H), 0, 0, $W, $H, 'Pixel', $ia)
}

# ---- 3. dim background rain ----
$font = New-Object System.Drawing.Font('MS Gothic', [float]($rainCell * 0.86), [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
$cols = [int]($W / $rainCell); $rows = [int]($H / $rainCell) + 1
for ($c = 0; $c -lt $cols; $c++) {
  for ($s = 0; $s -lt 2; $s++) {
    $len = 4 + $rng.Next([int][math]::Max(4, $rows)); $head = $rng.Next(-2, $rows + 4)
    for ($k = 0; $k -lt $len; $k++) {
      $row = $head - $k; if ($row -lt 0 -or $row -ge $rows) { continue }
      $px = $c * $rainCell; $py = $row * $rainCell
      if ((Inside ($px + $rainCell / 2) ($py + $rainCell / 2)) -gt 0.05) { continue }
      $t = $k / $len
      $a = if ($k -eq 0) { 140 } else { [int](100 * [math]::Pow(1 - $t, 1.8)) + 10 }
      $br = New-Object System.Drawing.SolidBrush $(if ($k -eq 0) { Col $a 170 255 185 } else { Col $a 0 ([int](200 - 90 * $t)) 50 })
      $g.DrawString([string]$glyphs[$rng.Next($glyphs.Count)], $font, $br, [float]$px, [float]$py); $br.Dispose()
    }
  }
}

# ---- 4. bloom + faint body ----
$glowSrc = New-Object System.Drawing.Bitmap $W, $H
$gg = [System.Drawing.Graphics]::FromImage($glowSrc); $gg.SmoothingMode = 'AntiAlias'; $gg.Clear([System.Drawing.Color]::Transparent)
$gg.FillPath((New-Object System.Drawing.SolidBrush (Col 255 0 255 80)), $path); $gg.Dispose()
$f1 = [int][math]::Max(6, $textH / 4); $f2 = [int][math]::Max(3, $textH / 12)
$b1 = Blur $glowSrc $f1; Overlay $b1 0.42; $b1.Dispose()
$b2 = Blur $glowSrc $f2; Overlay $b2 0.26; $b2.Dispose()
$g.FillPath((New-Object System.Drawing.SolidBrush (Col 84 0 255 90)), $path)

# ---- 5. the text, written in code ----
$lfont = New-Object System.Drawing.Font('MS Gothic', [float]($lcell * 0.95), [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
# Every cell that touches a letter gets a character, clipped to the exact outline,
# so diagonals and curves stay crisp instead of breaking up on the grid.
$g.SetClip($path)
$q = [math]::Max(1, [int]($lcell / 4))
for ($py = 0; $py -lt $H; $py += $lcell) {
  for ($px = 0; $px -lt $W; $px += $lcell) {
    $hit = [math]::Max([math]::Max((Inside ($px + $q) ($py + $q)), (Inside ($px + $lcell - $q) ($py + $q))), [math]::Max((Inside ($px + $q) ($py + $lcell - $q)), (Inside ($px + $lcell - $q) ($py + $lcell - $q))))
    $hit = [math]::Max($hit, (Inside ($px + $lcell / 2) ($py + $lcell / 2)))
    if ($hit -lt 0.1) { continue }
    $roll = $rng.NextDouble()
    $color = if ($roll -lt 0.07) { Col 255 225 255 230 } elseif ($roll -lt 0.35) { Col 255 90 255 120 } else { Col ([int](190 + 65 * $rng.NextDouble())) 0 ([int](205 + 50 * $rng.NextDouble())) 65 }
    $br = New-Object System.Drawing.SolidBrush $color
    $g.DrawString([string]$glyphs[$rng.Next($glyphs.Count)], $lfont, $br, [float]($px - 1), [float]($py - 1)); $br.Dispose()
  }
}
$g.ResetClip()
# a fine luminous edge keeps the letterforms sharp when GitHub scales the banner down
# drawn outside the letters only: overlapping contours inside variable-font glyphs stay hidden
$g.SetClip($path, [System.Drawing.Drawing2D.CombineMode]::Exclude)
$g.DrawPath((New-Object System.Drawing.Pen (Col 150 120 255 150), ([float][math]::Max(2.4, $textH / 35))), $path)
$g.ResetClip()

# ---- 6. optional tagline (hero) ----
if ($Tagline) {
  $tf = New-Object System.Drawing.Font('Cascadia Mono', 22, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
  $sz = $g.MeasureString($Tagline, $tf)
  $g.DrawString($Tagline, $tf, (New-Object System.Drawing.SolidBrush (Col 220 120 255 150)), [float](($W - $sz.Width) / 2), [float]($H * 0.80 - $sz.Height / 2))
}

# ---- 7. vignette ----
$vp = New-Object System.Drawing.Drawing2D.GraphicsPath
$vp.AddEllipse([float](-$W * 0.15), [float](-$H * 0.6), [float]($W * 1.3), [float]($H * 2.2))
$vb = New-Object System.Drawing.Drawing2D.PathGradientBrush $vp
$vb.CenterColor = Col 0 0 0 0; $vb.SurroundColors = @(Col 235 0 0 0)
$vb.FocusScales = New-Object System.Drawing.PointF 0.6, 0.45
$g.FillRectangle($vb, 0, 0, $W, $H)
$g.Dispose()

# ---- 8. rounded corners (transparent outside) ----
$final = New-Object System.Drawing.Bitmap $W, $H, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$gf = [System.Drawing.Graphics]::FromImage($final); $gf.SmoothingMode = 'AntiAlias'; $gf.Clear([System.Drawing.Color]::Transparent)
$rad = if ($Kind -eq 'sub') { 12 } else { 18 }
$rr = New-Object System.Drawing.Drawing2D.GraphicsPath
$rr.AddArc(0, 0, 2 * $rad, 2 * $rad, 180, 90); $rr.AddArc($W - 2 * $rad - 1, 0, 2 * $rad, 2 * $rad, 270, 90)
$rr.AddArc($W - 2 * $rad - 1, $H - 2 * $rad - 1, 2 * $rad, 2 * $rad, 0, 90); $rr.AddArc(0, $H - 2 * $rad - 1, 2 * $rad, 2 * $rad, 90, 90); $rr.CloseFigure()
$tb = New-Object System.Drawing.TextureBrush $bmp
$gf.FillPath($tb, $rr)
$gf.DrawPath((New-Object System.Drawing.Pen (Col 70 0 255 90), 1.5), $rr)
$gf.Dispose()
$final.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$final.Dispose(); $bmp.Dispose(); $mask.Dispose(); $glowSrc.Dispose()
"saved $Out"
