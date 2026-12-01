param(
    [string]$OutputPath = (Join-Path $PSScriptRoot '..\dist\kiniffel.ico'),
    [string]$SourceDir = (Join-Path $PSScriptRoot '..\assets\icons')
)

# Build a multi-size Windows .ico from the raw RGBA icon files that the game
# already embeds. Keeping this procedural avoids checking in a generated file
# and keeps the Windows icon in sync with assets/icons/kniffel.svg.
$ErrorActionPreference = 'Stop'

$sizes = @(16, 32, 64)
$entries = New-Object System.Collections.ArrayList

foreach ($size in $sizes) {
    $rgbaPath = Join-Path $SourceDir ("kniffel-{0}.rgba" -f $size)
    if (-not (Test-Path -LiteralPath $rgbaPath)) {
        throw "Icon source not found: $rgbaPath"
    }

    $rgba = [IO.File]::ReadAllBytes($rgbaPath)
    $expected = $size * $size * 4
    if ($rgba.Length -ne $expected) {
        throw "Unexpected size for ${rgbaPath}: $($rgba.Length) bytes (expected $expected)"
    }

    $rowBytes = [int]([Math]::Ceiling($size / 32.0) * 4)
    $maskBytes = $rowBytes * $size
    $pixelBytes = $expected
    $imageSize = 40 + $pixelBytes + $maskBytes

    $stream = New-Object IO.MemoryStream
    $writer = New-Object IO.BinaryWriter($stream)

    # BITMAPINFOHEADER for a 32-bit BGRA DIB with an AND mask.
    $writer.Write([uint32]40)                    # biSize
    $writer.Write([int32]$size)                  # biWidth
    $writer.Write([int32]($size * 2))            # biHeight (XOR + AND)
    $writer.Write([uint16]1)                     # biPlanes
    $writer.Write([uint16]32)                    # biBitCount
    $writer.Write([uint32]0)                     # BI_RGB
    $writer.Write([uint32]($pixelBytes + $maskBytes))
    $writer.Write([int32]0)                      # biXPelsPerMeter
    $writer.Write([int32]0)                      # biYPelsPerMeter
    $writer.Write([uint32]0)                     # biClrUsed
    $writer.Write([uint32]0)                     # biClrImportant

    # DIB pixel rows are stored bottom-up as BGRA.
    for ($y = $size - 1; $y -ge 0; $y--) {
        for ($x = 0; $x -lt $size; $x++) {
            $i = (($y * $size) + $x) * 4
            $writer.Write([byte]$rgba[$i + 2])
            $writer.Write([byte]$rgba[$i + 1])
            $writer.Write([byte]$rgba[$i])
            $writer.Write([byte]$rgba[$i + 3])
        }
    }

    # 1-bit AND mask, also bottom-up and padded to 32-bit rows.
    for ($y = $size - 1; $y -ge 0; $y--) {
        $row = New-Object byte[] $rowBytes
        for ($x = 0; $x -lt $size; $x++) {
            $i = (($y * $size) + $x) * 4
            if ($rgba[$i + 3] -eq 0) {
                $byteIndex = [int][Math]::Floor($x / 8)
                $bit = 0x80 -shr ($x % 8)
                $row[$byteIndex] = [byte]($row[$byteIndex] -bor $bit)
            }
        }
        $writer.Write([byte[]]$row)
    }

    $writer.Flush()
    [void]$entries.Add([pscustomobject]@{
        Size = $size
        Data = $stream.ToArray()
    })
    $writer.Dispose()
    $stream.Dispose()
}

$fullOutputPath = [IO.Path]::GetFullPath($OutputPath)
$outputDir = [IO.Path]::GetDirectoryName($fullOutputPath)
if ($outputDir) {
    [void][IO.Directory]::CreateDirectory($outputDir)
}

$outStream = New-Object IO.MemoryStream
$outWriter = New-Object IO.BinaryWriter($outStream)

# ICONDIR
$outWriter.Write([uint16]0)                    # reserved
$outWriter.Write([uint16]1)                    # type: icon
$outWriter.Write([uint16]$entries.Count)

# ICONDIRENTRY records
$offset = 6 + (16 * $entries.Count)
foreach ($entry in $entries) {
    $outWriter.Write([byte]$entry.Size)        # width (0 means 256)
    $outWriter.Write([byte]$entry.Size)        # height
    $outWriter.Write([byte]0)                  # color count
    $outWriter.Write([byte]0)                  # reserved
    $outWriter.Write([uint16]1)                # color planes
    $outWriter.Write([uint16]32)               # bits per pixel
    $outWriter.Write([uint32]$entry.Data.Length)
    $outWriter.Write([uint32]$offset)
    $offset += $entry.Data.Length
}

foreach ($entry in $entries) {
    $outWriter.Write([byte[]]$entry.Data)
}

$outWriter.Flush()
[IO.File]::WriteAllBytes($fullOutputPath, $outStream.ToArray())
$outWriter.Dispose()
$outStream.Dispose()

Write-Host "Created $fullOutputPath ($($entries.Count) sizes)"
