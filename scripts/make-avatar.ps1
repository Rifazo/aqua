# Renders a Matrix-style avatar: a letter formed out of glowing code, inside dim digital rain.
# Usage: powershell -File scripts/make-avatar.ps1 -Out avatar.png [-Letter R] [-Seed 7]
param([string]$Out = "$env:TEMP\avatar.png", [string]$Letter = "R", [int]$Seed = 7, [int]$Size = 1024)
Add-Type -AssemblyName System.Drawing
$rng = New-Object System.Random $Seed
$glyphs = (0xFF66..0xFF9D | ForEach-Object { [char]$_ }) + ('0123456789'.ToCharArray())
function Col($a, $r, $g, $b) { [System.Drawing.Color]::FromArgb([int][math]::Max(0,[math]::Min(255,$a)), $r, $g, $b) }

# ---- 1. letter mask (clean geometric typeface, centred) ----
$path = New-Object System.Drawing.Drawing2D.GraphicsPath
$path.FillMode = 'Winding'   # variable fonts overlap contours; Alternate mode would punch holes
$family = if ((New-Object System.Drawing.Text.InstalledFontCollection).Families.Name -contains 'Bahnschrift') { 'Bahnschrift' } else { 'Segoe UI' }
$path.AddString($Letter, (New-Object System.Drawing.FontFamily $family), [int][System.Drawing.FontStyle]::Bold, [float]($Size * 0.78), (New-Object System.Drawing.PointF 0,0), [System.Drawing.StringFormat]::GenericTypographic)
$bnd = $path.GetBounds()
$scale = ($Size * 0.56) / $bnd.Height
$m = New-Object System.Drawing.Drawing2D.Matrix
$m.Translate([float]($Size/2), [float]($Size/2)); $m.Scale([float]$scale, [float]$scale)
$m.Translate([float](-$bnd.X - $bnd.Width/2), [float](-$bnd.Y - $bnd.Height/2))
$path.Transform($m)
$mask = New-Object System.Drawing.Bitmap $Size, $Size
$gm = [System.Drawing.Graphics]::FromImage($mask); $gm.SmoothingMode = 'AntiAlias'; $gm.Clear([System.Drawing.Color]::Black)
$gm.FillPath([System.Drawing.Brushes]::White, $path); $gm.Dispose()
function Inside([int]$x, [int]$y) { if ($x -lt 0 -or $y -lt 0 -or $x -ge $Size -or $y -ge $Size) { return 0 }; $mask.GetPixel($x, $y).R / 255.0 }

# ---- 2. canvas ----
$bmp = New-Object System.Drawing.Bitmap $Size, $Size
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = 'AntiAlias'; $g.TextRenderingHint = 'AntiAliasGridFit'; $g.InterpolationMode = 'HighQualityBicubic'
$g.Clear((Col 255 2 6 3))

function Blur([System.Drawing.Bitmap]$src, [int]$factor) {
  $small = New-Object System.Drawing.Bitmap ([int]($src.Width / $factor)), ([int]($src.Height / $factor))
  $gs = [System.Drawing.Graphics]::FromImage($small); $gs.InterpolationMode = 'HighQualityBicubic'
  $gs.DrawImage($src, 0, 0, $small.Width, $small.Height); $gs.Dispose()
  $big = New-Object System.Drawing.Bitmap $src.Width, $src.Height
  $gb = [System.Drawing.Graphics]::FromImage($big); $gb.InterpolationMode = 'HighQualityBicubic'
  $gb.DrawImage($small, 0, 0, $big.Width, $big.Height); $gb.Dispose(); $small.Dispose(); $big
}
function Overlay([System.Drawing.Bitmap]$img, [double]$alpha) {
  $ia = New-Object System.Drawing.Imaging.ImageAttributes
  $cm = New-Object System.Drawing.Imaging.ColorMatrix; $cm.Matrix33 = [float]$alpha; $ia.SetColorMatrix($cm)
  $g.DrawImage($img, (New-Object System.Drawing.Rectangle 0,0,$Size,$Size), 0, 0, $Size, $Size, 'Pixel', $ia)
}

# ---- 3. background rain (dim, recedes behind the letter) ----
$cell = 22
$font = New-Object System.Drawing.Font('MS Gothic', 19, [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
$cols = [int]($Size / $cell); $rows = [int]($Size / $cell) + 1
for ($c = 0; $c -lt $cols; $c++) {
  for ($s = 0; $s -lt 2; $s++) {
    $len = 5 + $rng.Next(20); $head = $rng.Next(-3, $rows + 6)
    for ($k = 0; $k -lt $len; $k++) {
      $row = $head - $k; if ($row -lt 0 -or $row -ge $rows) { continue }
      $x = $c * $cell; $y = $row * $cell
      if ((Inside ($x + $cell/2) ($y + $cell/2)) -gt 0.05) { continue }   # the letter gets its own code
      $t = $k / $len
      $a = if ($k -eq 0) { 150 } else { [int](110 * [math]::Pow(1 - $t, 1.8)) + 10 }
      $br = New-Object System.Drawing.SolidBrush $(if ($k -eq 0) { Col $a 170 255 185 } else { Col $a 0 ([int](200 - 90*$t)) 50 })
      $g.DrawString([string]$glyphs[$rng.Next($glyphs.Count)], $font, $br, [float]$x, [float]$y); $br.Dispose()
    }
  }
}

# ---- 4. bloom under the letter ----
$glowSrc = New-Object System.Drawing.Bitmap $Size, $Size
$gg = [System.Drawing.Graphics]::FromImage($glowSrc); $gg.SmoothingMode = 'AntiAlias'; $gg.Clear([System.Drawing.Color]::Transparent)
$gg.FillPath((New-Object System.Drawing.SolidBrush (Col 255 0 255 80)), $path); $gg.Dispose()
$b1 = Blur $glowSrc 48; Overlay $b1 0.42; $b1.Dispose()
$b2 = Blur $glowSrc 16; Overlay $b2 0.26; $b2.Dispose()
# faint body so the silhouette reads cleanly between characters
$g.FillPath((New-Object System.Drawing.SolidBrush (Col 46 0 255 90)), $path)

# ---- 5. the letter, written in code ----
$lcell = 16
$lfont = New-Object System.Drawing.Font('MS Gothic', 15, [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
for ($y = 0; $y -lt $Size; $y += $lcell) {
  for ($x = 0; $x -lt $Size; $x += $lcell) {
    $cov = ((Inside ($x+4) ($y+4)) + (Inside ($x+12) ($y+4)) + (Inside ($x+4) ($y+12)) + (Inside ($x+12) ($y+12))) / 4
    if ($cov -lt 0.5) { continue }
    $roll = $rng.NextDouble()
    $color = if ($roll -lt 0.07) { Col 255 225 255 230 }            # bright "heads"
             elseif ($roll -lt 0.35) { Col 255 90 255 120 }
             else { Col ([int](190 + 65*$rng.NextDouble())) 0 ([int](205 + 50*$rng.NextDouble())) 65 }
    $br = New-Object System.Drawing.SolidBrush $color
    $g.DrawString([string]$glyphs[$rng.Next($glyphs.Count)], $lfont, $br, [float]($x - 1), [float]($y - 1)); $br.Dispose()
  }
}

# ---- 6. subtle vignette ----
$vp = New-Object System.Drawing.Drawing2D.GraphicsPath
$vp.AddEllipse([float](-$Size*0.2), [float](-$Size*0.2), [float]($Size*1.4), [float]($Size*1.4))
$vb = New-Object System.Drawing.Drawing2D.PathGradientBrush $vp
$vb.CenterColor = Col 0 0 0 0; $vb.SurroundColors = @(Col 230 0 0 0)
$vb.FocusScales = New-Object System.Drawing.PointF 0.55, 0.55
$g.FillRectangle($vb, 0, 0, $Size, $Size)

$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose(); $mask.Dispose(); $glowSrc.Dispose()
"saved $Out (font: $family)"
