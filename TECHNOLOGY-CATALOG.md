# Catalog seed — not supported-feature claims
20 language targets: JavaScript, TypeScript, Python, Java, C#, PHP, C, C++, Rust, Go; Kotlin, Dart, Swift, Ruby, Lua; R, Scala, Elixir, Zig, Perl. Also catalog SQL, HTML/CSS, Bash and PowerShell as separate technology kinds. Prioritize adoption plus feasibility; see RESEARCH-REPORT.md.

## Framework/library candidates (55+)
| Language | Candidates | Dependency/build tools |
|---|---|---|
| JS/TS | React, Next.js, Vue, Nuxt, Angular, Svelte, SvelteKit, Express, NestJS, Redux (library), React Native, Electron, Astro, Remix, Fastify, Hono, Vite (build tool), Expo (toolchain) | Node/npm/pnpm/Yarn/Bun |
| Python | Django, Flask, FastAPI, Pyramid, Streamlit, PyTorch, TensorFlow, Keras, NumPy, pandas | uv/pip/Poetry/Conda/venv |
| PHP | Laravel, Symfony, CodeIgniter, Slim, CakePHP | Composer, PHP extensions |
| Java/Kotlin | Spring Boot, Quarkus, Micronaut, Jakarta EE, Ktor, Jetpack Compose | JDK/Maven/Gradle/Android SDK |
| C# | ASP.NET Core, Blazor, .NET MAUI, Avalonia, Unity (engine) | .NET SDK/NuGet/MSBuild |
| Rust | Axum, Actix Web, Rocket, Tauri, Bevy | rustup/Cargo |
| Go | Gin, Fiber, Echo, Chi | Go modules |
| Dart | Flutter | Flutter SDK/Dart pub |
| Swift | SwiftUI, Vapor | Xcode/SwiftPM/CocoaPods |
| Ruby | Rails, Sinatra | RubyGems/Bundler |
| C/C++ | Qt, SDL, Unreal Engine (engine) | CMake/vcpkg/Conan/Ninja/MSVC/Clang |
| Lua/R/Scala/Elixir/Zig/Perl | LÖVE, Shiny, Play, Phoenix, Zig std/build, Mojolicious | LuaRocks/R package tools/sbt/Mix/zig build/cpanm |
| Other | Godot (engine, GDScript/C#), embedded SDKs | provider-specific |
Some entries are engines or tooling, not frameworks; normalize kinds in schema before published counts.

25+ tool candidates: npm, pnpm, Yarn, Bun, Composer, pip, uv, Poetry, Conda, Cargo, rustup, Maven, Gradle, NuGet, MSBuild, Go Modules, RubyGems, Bundler, CocoaPods, SwiftPM, CMake, vcpkg, Conan, Ninja, Dart pub, Android SDK Manager, LuaRocks, sbt, Mix, cpanm, WinGet, Homebrew, Scoop. Candidate list only; verify docs, versions, licenses and OS support per entry.

## Provider metadata contract
id, type, language links, support tier, OS/arch, version scheme, channels, source URL, checksum/signature policy, dependency predicates, install/detect/verify strategy IDs, runtime isolation, project manifests, run/build/test adapters, requirements, license reference, last reviewed, limitations. No arbitrary commands in remotely delivered data. Distinguish catalog-only, detection-only, managed-experimental and verified.

## Example manifest mappings
JS: package.json engines/packageManager, npm/pnpm/yarn lockfiles and .nvmrc; PHP composer.json/lock and ext requirements; Python pyproject/requirements/uv.lock; Java pom.xml/build.gradle and wrappers; Rust Cargo.toml/lock/rust-toolchain.toml; Go go.mod; Dart pubspec; .NET csproj/global.json; Ruby Gemfile; CMakeLists; Dockerfile/Compose. Never execute during discovery.
