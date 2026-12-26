# Draws the package's pictures. Only needed after changing the design.
Add-Type -AssemblyName System.Drawing
$folder = Join-Path $PSScriptRoot 'Images'
New-Item -ItemType Directory -Force $folder | Out-Null

function New-Canvas([int]$Width, [int]$Height) {
    $picture = [Drawing.Bitmap]::new($Width, $Height)
    $canvas = [Drawing.Graphics]::FromImage($picture)
    $canvas.SmoothingMode = 'AntiAlias'
    $canvas.PixelOffsetMode = 'HighQuality'
    $canvas.TextRenderingHint = 'AntiAlias'
    $picture, $canvas
}

function Add-Triangle($Canvas, $Brush, [single]$X, [single]$Y, [single]$R) {
    $points = [Drawing.PointF[]]@(
        [Drawing.PointF]::new($X - 0.28 * $R, $Y - 0.47 * $R),
        [Drawing.PointF]::new($X + 0.55 * $R, $Y),
        [Drawing.PointF]::new($X - 0.28 * $R, $Y + 0.47 * $R))
    $Canvas.FillPolygon($Brush, $points)
}

# The same red disc as in the tray.
$red = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(0xe8, 0x2c, 0x3c))
function Save-Logo([string]$Name, [int]$Size, [single]$Fill) {
    $picture, $canvas = New-Canvas $Size $Size
    $d = $Size * $Fill
    $canvas.FillEllipse($red, ($Size - $d) / 2, ($Size - $d) / 2, $d, $d)
    Add-Triangle $canvas ([Drawing.Brushes]::White) ($Size / 2) ($Size / 2) ($d / 2)
    $picture.Save((Join-Path $folder $Name))
}
Save-Logo 'StoreLogo.png' 100 0.96
Save-Logo 'Square150x150Logo.scale-200.png' 300 0.5
Save-Logo 'Square44x44Logo.scale-200.png' 88 0.96
foreach ($size in 16, 24, 32, 48, 256) {
    Save-Logo "Square44x44Logo.targetsize-$size.png" $size 0.96
    Save-Logo "Square44x44Logo.targetsize-${size}_altform-unplated.png" $size 0.96
    Save-Logo "Square44x44Logo.targetsize-${size}_altform-lightunplated.png" $size 0.96
}

# Shown when choosing a widget to pin.
$picture, $canvas = New-Canvas 300 304
$canvas.Clear([Drawing.Color]::FromArgb(0x2b, 0x2b, 0x2b))
$cover = [Drawing.Rectangle]::new(18, 66, 110, 110)
$gradient = [Drawing.Drawing2D.LinearGradientBrush]::new($cover,
    [Drawing.Color]::FromArgb(0xe8, 0x2c, 0x3c), [Drawing.Color]::FromArgb(0x5b, 0x2a, 0x86), 45)
$canvas.FillRectangle($gradient, $cover)
Add-Triangle $canvas ([Drawing.Brushes]::White) 73 121 34
$bold = [Drawing.Font]::new('Segoe UI', 15, 'Bold', 'Pixel')
$small = [Drawing.Font]::new('Segoe UI', 13, 'Regular', 'Pixel')
$dim = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(0xb0, 0xb0, 0xb0))
$button = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(0x3d, 0x3d, 0x3d))
$canvas.FillEllipse($red, 18, 18, 20, 20)
Add-Triangle $canvas ([Drawing.Brushes]::White) 28 28 10
$canvas.DrawString('ytmr', $small, $dim, 44, 19)
$canvas.DrawString('Tên bài hát', $bold, [Drawing.Brushes]::White, 138, 98)
$canvas.DrawString('Nghệ sĩ', $small, $dim, 138, 120)
foreach ($x in 18, 108, 198) { $canvas.FillRectangle($button, $x, 240, 84, 36) }
$white = [Drawing.Brushes]::White
$canvas.FillRectangle($white, 143, 251, 5, 14)
$canvas.FillRectangle($white, 152, 251, 5, 14)
Add-Triangle $canvas $white 238 258 13
$canvas.FillRectangle($white, 246, 252, 2, 12)
$canvas.TranslateTransform(60, 258)
$canvas.ScaleTransform(-1, 1)
Add-Triangle $canvas $white 0 0 13
$canvas.FillRectangle($white, 8, -6, 2, 12)
$picture.Save((Join-Path $folder 'Widget.png'))
