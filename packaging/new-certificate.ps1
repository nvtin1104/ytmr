<#
Creates a self-signed certificate for build.ps1 -Thumbprint, or shows the one that exists.

The private key stays in this user's certificate store. Other computers only accept
the package after its public part, ytmr.cer, was added to their trusted people.
#>
$ErrorActionPreference = 'Stop'

# Together with the name this identifies the app: another subject is another app.
$subject = 'CN=ytmr'

$certificate = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
    Where-Object { $_.Subject -eq $subject -and $_.HasPrivateKey -and $_.NotAfter -gt (Get-Date) } |
    Sort-Object NotAfter | Select-Object -Last 1
if (-not $certificate) {
    $options = @{
        Type = 'Custom'
        Subject = $subject
        FriendlyName = 'ytmr package signing'
        KeyUsage = 'DigitalSignature'
        KeyLength = 3072
        HashAlgorithm = 'SHA256'
        NotAfter = (Get-Date).AddYears(5)
        CertStoreLocation = 'Cert:\CurrentUser\My'
        # Only for signing code, and not able to issue other certificates.
        TextExtension = '2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}'
    }
    $certificate = New-SelfSignedCertificate @options
}
"$($certificate.Thumbprint) $($certificate.Subject), valid until $($certificate.NotAfter.ToString('yyyy-MM-dd'))"
