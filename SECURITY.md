# Security and privacy

Plenty Bookmarks is built on one rule: **your data is yours.** This page says exactly what that means, so you (or anyone)
can check it against the code.

## What it promises

- **No ads, no analytics, no tracking, no crash reporting, no account.** The app contains no advertising or
  analytics libraries and never talks to Plenty Software or anyone else on its own.
- **Your data stays on the phone**, in the app's private storage, which other apps can't read.
- **No accidental cloud copies.** Android's cloud backup is switched off for the app (`allowBackup="false"`),
  so nothing ends up in Google's cloud. You move data yourself with *Your data*, or through your own Plenty
  Connect server.
- **Online only to the websites you save.** Bookmarks fetches a saved page's title, picture and offline copy, and
  checks links once a week, from the website itself and nowhere else; you can turn that off. It never asks a
  search engine, a preview service or Plenty Software about your links.
- **Locked folders are sealed on the phone**, so your Plenty Connect server keeps them but can't read them.
- **Encrypted when it leaves.** To your own Plenty Connect server: every request is signed with a key made in the
  phone's hardware keystore (it can't be copied out), and the content is encrypted (P-256 key agreement,
  HKDF-SHA256, AES-256-GCM) to the server's key, which the phone checks against the fingerprint in the QR code.
- **Sync with your other phone** (Other ways to sync): the two phones pair once by QR code and both confirm a
  six-digit code; every round after that is mutually authenticated and encrypted with fresh keys (ECDH P-256,
  HKDF, AES-256-GCM), only on your own Wi-Fi, and only while a round runs. Sent once to another phone (Move to a
  new phone, Share with someone), your data is encrypted with a one-time key that's only in the QR code.
- **No plain http on the internet.** http:// is only used for addresses on your own network (192.168..., 10...,
  .local, Tailscale); anything going out to the internet must be https.
- **App lock**: fingerprint, PIN or pattern (Settings › Privacy and security). PINs and patterns are stored as a
  salted PBKDF2-SHA256 hash, not the PIN itself.
- **Hide from screenshots**: keeps the app out of screenshots, screen recordings and the recent-apps preview.
- **Only the permissions it needs**, each explained when it's asked for: notifications, exact alarms and starting at boot (reminders and the weekly link check), Wi-Fi state and
  multicast (finding your other phone on your Wi-Fi), and fingerprint or face for App lock.
- **Settings files never hold secrets**: saving your settings to a file leaves out PINs, keys, tokens, passwords
  and server addresses.

## What it can't protect against

- Someone who has your unlocked phone, or a phone that's rooted or has malware with full access.
- What happens to data after you send it somewhere yourself (a file you share, an account you add).
- A website you save sees that your phone fetched it, as it would if you opened it in a browser.
- Your Plenty Connect server can read the household's shared data (that's how it passes it on). It's encrypted
  on the server's disk, so a copied disk or backup can't be read without its key. See plenty-connect's
  SECURITY.md.

## Reporting a problem

Found a way to get at someone's data, or anything else that weakens the promises above? Please tell us privately
first: open a [security advisory](https://github.com/plentysoftware/plenty-bookmarks/security/advisories/new) on this repo
(only the maintainers can see it). Say what you found and how to repeat it. You'll get an answer within a week,
and credit in the release notes if you'd like it.

Please don't open a public issue for security problems until they're fixed.
