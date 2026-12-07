# Signing the Windows release

Use the project owner's authorized Authenticode certificate in a Windows signing environment. Keep the private key and provider credentials outside the repository. For a certificate in the current user's Windows store, supply a private Tauri configuration overlay with these fields. Use the certificate provider's timestamp URL.

```json
{
  "bundle": {
    "windows": {
      "certificateThumbprint": "<authorized certificate thumbprint>",
      "digestAlgorithm": "sha256",
      "timestampUrl": "<certificate provider timestamp URL>",
      "tsp": true
    }
  }
}
```

From `apps/desktop`, run `npm run tauri build -- --config C:\path\to\signing.json --target x86_64-pc-windows-msvc -- --locked`. A cloud or hardware-backed signer can supply Tauri's `signCommand` instead. The provider's signing command must sign the file passed through Tauri's `%1` placeholder. [Tauri Windows code signing](https://v2.tauri.app/distribute/sign/windows/)

Verify the portable executable and installer with `signtool verify /pa /v <file>` or `Get-AuthenticodeSignature`. Check the expected publisher, a valid signature, and a valid timestamp. Generate SHA-256 checksums after signing and verify them against the exact files being published. The local QA artifacts were built without a signing certificate. [Tauri Windows bundle options](https://v2.tauri.app/reference/config/#windowsconfig)
