# screens-rust: failure

- commit: ce97b1e13b890cf32050a5fddb139d8b201f2463
- ref: rust
- run: https://github.com/plentysoftware/plenty-bookmarks/actions/runs/50374825490
- time: 2026-12-18T19:53:11Z

## Errors
```
error: could not compile `plenty-bookmarks` (lib) due to 1 previous error; 1 warning emitted
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
   Compiling chacha20poly1305 v0.11.0
   Compiling ndk v0.9.0
   Compiling jni v0.22.5
   Compiling x-wing v0.1.1
   Compiling futures v0.3.34
   Compiling parking_lot v0.12.5
   Compiling parley v0.13.0
   Compiling fluent v0.17.0
   Compiling rust-embed v8.14.0
   Compiling p256 v0.14.0
   Compiling p384 v0.14.0
   Compiling p521 v0.14.1
   Compiling turboshake v0.7.1
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-bookmarks/slint/internal/renderers/skia)
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-bookmarks/slint/internal/core-macros)
   Compiling arc-swap v1.9.5
   Compiling encoding_rs v0.8.44
   Compiling nom v8.0.0
   Compiling proc-macro-error-attr3 v3.1.1
   Compiling alloc-no-stdlib v2.0.4
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-bookmarks/slint/internal/backends/android-activity)
   Compiling alloc-stdlib v0.2.4
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-bookmarks/slint/internal/core)
   Compiling ureq v3.6.0
   Compiling proc-macro-error3 v3.1.1
   Compiling i18n-embed v0.16.0
   Compiling hpke v0.15.3
   Compiling cookie-factory v0.3.3
   Compiling skia-safe v0.157.0
   Compiling rand v0.10.5
   Compiling pbkdf2 v0.13.0
   Compiling unicode-normalization v0.1.26
   Compiling salsa20 v0.11.0
   Compiling plenty-protocol v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-protocol)
   Compiling secrecy v0.10.3
   Compiling bech32 v0.12.0
   Compiling core_detect v1.0.0
   Compiling io_tee v0.1.1
   Compiling unicode-properties v0.1.5
   Compiling strsim v0.11.1
   Compiling multiversion_no_op v1.0.0
   Compiling ammonia v4.2.6
   Compiling i18n-embed-fl v0.10.1
   Compiling age-core v0.13.0
   Compiling rusqlite v0.37.0
   Compiling stringprep v0.1.5
   Compiling plenty-sync v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-sync)
   Compiling scrypt v0.12.0
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-pdf)
   Compiling libreadability v0.3.0
   Compiling brotli-decompressor v5.0.3
   Compiling plenty-backup v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-backup)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-bookmarks/slint/internal/backends/selector)
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
   Compiling aes v0.9.4
   Compiling md-5 v0.11.0
   Compiling weezl v0.2.1
   Compiling rangemap v1.9.0
   Compiling plenty-ui v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-ui)
   Compiling lopdf v0.48.0
   Compiling plenty-links v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-links)
   Compiling age v0.13.0
   Compiling plenty-store v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-store)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-bookmarks/slint/api/rs/build)
   Compiling md-5 v0.10.6
   Compiling plenty-photo v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-photo)
   Compiling plenty-privacy v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-privacy)
   Compiling plenty-audio v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-audio)
   Compiling plenty-bookmarks v0.22.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/crates/app)
   Compiling bookmarks v0.22.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/crates/bookmarks)
   Compiling plenty-web v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-web)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-bookmarks/slint/api/rs/macros)
   Compiling bookmarks-logic v0.22.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/crates/logic)
   Compiling slint v1.20.0 (/home/runner/work/plenty-bookmarks/slint/api/rs/slint)
   Compiling plenty-shell v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-shell)
warning: plenty-bookmarks@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-bookmarks@0.22.0:     --> /home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-ui/ui/plenty.slint:6304:175
warning: plenty-bookmarks@0.22.0:      |
warning: plenty-bookmarks@0.22.0: 6304 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
warning: plenty-bookmarks@0.22.0:      |                                                            ^^^^^^^^^^^^^^
warning: plenty-bookmarks@0.22.0:      |
warning: plenty-bookmarks@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-bookmarks@0.22.0:     --> /home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-ui/ui/plenty.slint:6377:13
warning: plenty-bookmarks@0.22.0:      |
warning: plenty-bookmarks@0.22.0: 6377 |             viewport-height: rows.preferred-height;
warning: plenty-bookmarks@0.22.0:      |             ^^^^^^^^^^^^^^^
error[E0425]: cannot find function `open_link_dialog` in module `crate::settings`
    --> src/screens.rs:2033:34
     |
2033 |                 crate::settings::open_link_dialog(win, st);
     |                                  ^^^^^^^^^^^^^^^^ not found in `crate::settings`

warning: unused import: `type_words`
  --> src/settings.rs:16:5
   |
16 |     type_words, AppPhone, BinItem, BookmarksWindow, Ui, APP_ICON,
   |     ^^^^^^^^^^
   |
   = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

For more information about this error, try `rustc --explain E0425`.
warning: `plenty-bookmarks` (lib) generated 1 warning
warning: plenty-bookmarks@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-bookmarks@0.22.0:     --> /home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-ui/ui/plenty.slint:6304:175
warning: plenty-bookmarks@0.22.0:      |
warning: plenty-bookmarks@0.22.0: 6304 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
warning: plenty-bookmarks@0.22.0:      |                                                            ^^^^^^^^^^^^^^
warning: plenty-bookmarks@0.22.0:      |
warning: plenty-bookmarks@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-bookmarks@0.22.0:     --> /home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-ui/ui/plenty.slint:6377:13
warning: plenty-bookmarks@0.22.0:      |
warning: plenty-bookmarks@0.22.0: 6377 |             viewport-height: rows.preferred-height;
warning: plenty-bookmarks@0.22.0:      |             ^^^^^^^^^^^^^^^
error: could not compile `plenty-bookmarks` (lib) due to 1 previous error; 1 warning emitted
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
