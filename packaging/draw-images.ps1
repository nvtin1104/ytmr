# Draws the package's pictures and the buttons of the Widgets board. Only needed after changing the design.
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

# Buttons on the Widgets board.
$buttons = Join-Path (Split-Path $PSScriptRoot) 'crates\ytmr-host\src\board\icons'
New-Item -ItemType Directory -Force $buttons | Out-Null
$white = [Drawing.Brushes]::White

function Add-Pause($Canvas, [single]$X, [single]$Y, [single]$R) {
    $Canvas.FillRectangle($white, $X - 0.32 * $R, $Y - 0.4 * $R, 0.22 * $R, 0.8 * $R)
    $Canvas.FillRectangle($white, $X + 0.1 * $R, $Y - 0.4 * $R, 0.22 * $R, 0.8 * $R)
}

# A triangle against a bar; Direction -1 points left.
function Add-Skip($Canvas, $Brush, [single]$X, [single]$Y, [single]$R, [int]$Direction) {
    $points = [Drawing.PointF[]]@(
        [Drawing.PointF]::new($X - 0.5 * $R * $Direction, $Y - 0.55 * $R),
        [Drawing.PointF]::new($X + 0.35 * $R * $Direction, $Y),
        [Drawing.PointF]::new($X - 0.5 * $R * $Direction, $Y + 0.55 * $R))
    $Canvas.FillPolygon($Brush, $points)
    $Canvas.FillRectangle($Brush, $X + 0.43 * $R * $Direction - 0.08 * $R, $Y - 0.55 * $R, 0.16 * $R, 1.1 * $R)
}

$size = 104
foreach ($name in 'play', 'pause') {
    $picture, $canvas = New-Canvas $size $size
    $canvas.FillEllipse($red, 1, 1, $size - 2, $size - 2)
    if ($name -eq 'play') { Add-Triangle $canvas $white 52 52 46 } else { Add-Pause $canvas 52 52 46 }
    $picture.Save((Join-Path $buttons "$name.png"))
}
$size = 64
foreach ($theme in 'light', 'dark') {
    $brush = if ($theme -eq 'light') { $white } else { [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(0x20, 0x20, 0x20)) }
    foreach ($name in 'previous', 'next') {
        $picture, $canvas = New-Canvas $size $size
        Add-Skip $canvas $brush 32 32 30 $(if ($name -eq 'next') { 1 } else { -1 })
        $picture.Save((Join-Path $buttons "$name-$theme.png"))
    }
}

# Shown when choosing a widget to pin. Drawn like the medium card.
$picture, $canvas = New-Canvas 300 304
$canvas.Clear([Drawing.Color]::FromArgb(0x2b, 0x2b, 0x2b))
$cover = [Drawing.Rectangle]::new(96, 48, 108, 108)
$gradient = [Drawing.Drawing2D.LinearGradientBrush]::new($cover,
    [Drawing.Color]::FromArgb(0xe8, 0x2c, 0x3c), [Drawing.Color]::FromArgb(0x5b, 0x2a, 0x86), 45)
$canvas.FillRectangle($gradient, $cover)
Add-Triangle $canvas $white 150 102 34
$bold = [Drawing.Font]::new('Segoe UI', 15, 'Bold', 'Pixel')
$small = [Drawing.Font]::new('Segoe UI', 13, 'Regular', 'Pixel')
$dim = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(0xb0, 0xb0, 0xb0))
$center = [Drawing.StringFormat]::new()
$center.Alignment = 'Center'
$canvas.FillEllipse($red, 16, 14, 20, 20)
Add-Triangle $canvas $white 26 24 10
$canvas.DrawString('Youtube MWrap', $small, $dim, 42, 15)
$canvas.DrawString('Song title', $bold, $white, 150, 164, $center)
$canvas.DrawString('Artist', $small, $dim, 150, 186, $center)
$canvas.FillEllipse($red, 130, 218, 40, 40)
Add-Pause $canvas 150 238 17
Add-Skip $canvas $white 104 238 13 -1
Add-Skip $canvas $white 196 238 13 1
$picture.Save((Join-Path $folder 'Widget.png'))
