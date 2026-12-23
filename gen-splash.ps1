Add-Type -AssemblyName System.Drawing

$W = 1024; $H = 768
$bmp = New-Object System.Drawing.Bitmap $W, $H
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$black = [System.Drawing.Brushes]::Black
$white = [System.Drawing.Color]::FromArgb(235,235,235)
$whitePen2 = New-Object System.Drawing.Pen $white, 2
$whitePen1 = New-Object System.Drawing.Pen $white, 1
$whiteBrush = New-Object System.Drawing.SolidBrush $white
$g.FillRectangle($black, 0, 0, $W, $H)

$margin = 36
$g.DrawRectangle($whitePen2, $margin, $margin, $W - 2*$margin, $H - 2*$margin)
$margin2 = $margin + 10
$g.DrawRectangle($whitePen1, $margin2, $margin2, $W - 2*$margin2, $H - 2*$margin2)

function Draw-Flower($cx, $cy, $r, $petals) {
    for ($i = 0; $i -lt $petals; $i++) {
        $ang = 2 * [Math]::PI * $i / $petals
        $px = $cx + [Math]::Cos($ang) * $r * 0.55
        $py = $cy + [Math]::Sin($ang) * $r * 0.55
        $pr = $r * 0.55
        $g.DrawEllipse($whitePen2, $px - $pr, $py - $pr, $pr*2, $pr*2)
    }
    $cr = $r * 0.22
    $g.FillEllipse($whiteBrush, $cx - $cr, $cy - $cr, $cr*2, $cr*2)
}

$offset = $margin + 34
$cornerR = 26
foreach ($pt in @(@($offset,$offset), @(($W - $offset),$offset), @($offset,($H - $offset)), @(($W - $offset),($H - $offset)))) {
    Draw-Flower $pt[0] $pt[1] $cornerR 6
}

$topY = $margin + 18
$botY = $H - $margin - 18
$startX = $offset + 90
$endX = $W - $offset - 90
$n = 6
$step = ($endX - $startX) / ($n - 1)
for ($i = 0; $i -lt $n; $i++) {
    $x = $startX + $step * $i
    Draw-Flower $x $topY 10 5
    Draw-Flower $x $botY 10 5
}

$leftX = $margin + 18
$rightX = $W - $margin - 18
$startY = $offset + 90
$endY = $H - $offset - 90
$ns = 4
$stepY = ($endY - $startY) / ($ns - 1)
for ($i = 0; $i -lt $ns; $i++) {
    $y = $startY + $stepY * $i
    Draw-Flower $leftX $y 10 5
    Draw-Flower $rightX $y 10 5
}

$titleFont = New-Object System.Drawing.Font "Arial", 40, ([System.Drawing.FontStyle]::Bold)
$title = "UNDERLIX OS"
$sz = $g.MeasureString($title, $titleFont)
$tx = ($W - $sz.Width) / 2
$ty = $H * 0.70
$g.DrawString($title, $titleFont, $whiteBrush, $tx, $ty)

$ruleY = $ty + $sz.Height + 14
$ruleW = $sz.Width * 0.9
$g.DrawLine($whitePen1, ($W/2 - $ruleW/2), $ruleY, ($W/2 + $ruleW/2), $ruleY)

$subFont = New-Object System.Drawing.Font "Arial", 16
$subBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(170,170,170))
$sub = "an independent unix-like system"
$sz2 = $g.MeasureString($sub, $subFont)
$g.DrawString($sub, $subFont, $subBrush, ($W - $sz2.Width)/2, $ruleY + 10)

$bmp.Save("D:\Code\Underlix\iso_root\underlix-splash.png", [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose()
$bmp.Dispose()
Write-Host "Saved to D:\Code\Underlix\iso_root\underlix-splash.png"
