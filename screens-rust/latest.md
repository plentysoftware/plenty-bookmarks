# screens-rust: failure

- commit: 0d09a8aff5ff2bd2b162a9fa065f7e847d8917e5
- ref: rust
- run: https://github.com/plentysoftware/plenty-bookmarks/actions/runs/50386567289
- time: 2026-12-18T21:15:35Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:processDebugNavigationResources' (registered by plugin 'com.android.internal.application').
> Could not resolve all files for configuration ':app:debugRuntimeClasspath'.
   > Could not resolve com.google.guava:guava:31.1-android.
     Required by:
         project ':app' > project ':shell' > androidx.health.connect:connect-client:1.1.0
```
## End of the log
```
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-bookmarks/slint/internal/core)
   Compiling ureq v3.6.0
   Compiling proc-macro-error3 v3.1.1
   Compiling i18n-embed v0.16.0
   Compiling hpke v0.15.3
   Compiling skia-safe v0.157.0
   Compiling cookie-factory v0.3.3
   Compiling rand v0.10.5
   Compiling pbkdf2 v0.13.0
   Compiling unicode-normalization v0.1.26
   Compiling salsa20 v0.11.0
   Compiling plenty-protocol v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-protocol)
   Compiling secrecy v0.10.3
   Compiling io_tee v0.1.1
   Compiling unicode-properties v0.1.5
   Compiling strsim v0.11.1
   Compiling multiversion_no_op v1.0.0
   Compiling bech32 v0.12.0
   Compiling core_detect v1.0.0
   Compiling age-core v0.13.0
   Compiling i18n-embed-fl v0.10.1
   Compiling ammonia v4.2.6
   Compiling stringprep v0.1.5
   Compiling rusqlite v0.37.0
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
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling lopdf v0.48.0
   Compiling plenty-links v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-links)
   Compiling age v0.13.0
   Compiling plenty-store v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-store)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-bookmarks/slint/api/rs/build)
   Compiling md-5 v0.10.6
   Compiling plenty-photo v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-photo)
   Compiling plenty-audio v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-audio)
   Compiling plenty-bookmarks v0.22.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/crates/app)
   Compiling plenty-privacy v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-privacy)
   Compiling bookmarks v0.22.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/crates/bookmarks)
   Compiling plenty-web v0.33.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/plenty-core/crates/plenty-web)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-bookmarks/slint/api/rs/macros)
   Compiling slint v1.20.0 (/home/runner/work/plenty-bookmarks/slint/api/rs/slint)
   Compiling bookmarks-logic v0.22.0 (/home/runner/work/plenty-bookmarks/plenty-bookmarks/crates/logic)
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
    Finished `release` profile [optimized] target(s) in 2m 29s
     Copying libraries to /home/runner/work/plenty-bookmarks/plenty-bookmarks/crates/app/jniLibs
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
> Task :app:preBuild UP-TO-DATE
> Task :app:preDebugBuild UP-TO-DATE
> Task :app:mergeDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateDebugResources
> Task :app:packageDebugResources
> Task :shell:preBuild UP-TO-DATE
> Task :shell:preDebugBuild UP-TO-DATE
> Task :shell:processDebugNavigationResources
> Task :app:processDebugNavigationResources FAILED
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_5-1797628518076.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-bookmarks/plenty-bookmarks/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:processDebugNavigationResources' (registered by plugin 'com.android.internal.application').
> Could not resolve all files for configuration ':app:debugRuntimeClasspath'.
   > Could not resolve com.google.guava:guava:31.1-android.
     Required by:
         project ':app' > project ':shell' > androidx.health.connect:connect-client:1.1.0
      > Could not resolve com.google.guava:guava:31.1-android.
         > Could not get resource 'https://repo.maven.apache.org/maven2/com/google/guava/guava/31.1-android/guava-31.1-android.pom'.
            > Could not GET 'https://repo.maven.apache.org/maven2/com/google/guava/guava/31.1-android/guava-31.1-android.pom'.
               > Received status code 429 from server: Too Many Requests
   > Could not resolve org.jetbrains.kotlinx:kotlinx-coroutines-guava:1.9.0.
     Required by:
         project ':app' > project ':shell' > androidx.health.connect:connect-client:1.1.0
      > Repository MavenRepo is disabled due to earlier error below:
         > Could not resolve org.jetbrains.kotlinx:kotlinx-coroutines-guava:1.7.3.
            > Could not get resource 'https://repo.maven.apache.org/maven2/org/jetbrains/kotlinx/kotlinx-coroutines-guava/1.7.3/kotlinx-coroutines-guava-1.7.3.pom'.
               > Could not GET 'https://repo.maven.apache.org/maven2/org/jetbrains/kotlinx/kotlinx-coroutines-guava/1.7.3/kotlinx-coroutines-guava-1.7.3.pom'.
                  > Received status code 429 from server: Too Many Requests
> There is 1 more failure with an identical cause.

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 17s
4 actionable tasks: 4 executed
```
