# Info.plist – benötigte Ergänzungen

In Xcode über den Info-Tab des Targets oder direkt als Rohtext in die
`Info.plist` einfügen:

```xml
<key>NSLocalNetworkUsageDescription</key>
<string>CachySync sucht im lokalen WLAN nach deinem CachyOS-Rechner, um Zwischenablage und Dateien zu synchronisieren.</string>

<key>NSBonjourServices</key>
<array>
    <string>_cachysync._tcp</string>
</array>

<key>NSCameraUsageDescription</key>
<string>Zum Scannen des QR-Codes beim Koppeln mit deinem CachyOS-Rechner.</string>
```

Ohne `NSLocalNetworkUsageDescription` + `NSBonjourServices` verweigert
iOS 14+ jeden Zugriff auf `NWBrowser`/Bonjour im lokalen Netz.
