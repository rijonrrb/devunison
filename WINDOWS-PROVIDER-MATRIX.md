# Windows-first provider matrix — 2026-12-03
L=live metadata or local probe, D=major official docs reviewed, C=catalog candidate requiring release-specific validation before managed support. No catalog-only tool advertised as supported. macOS deferred; Windows ARM64 separately gated. Pin actual versions from project and upstream metadata. No global PATH changes.
| Runtime | Windows strategy | Evidence |
|---|---|---|
| Node | official portable ZIP/exe, npm as needed; engines/.nvmrc/packageManager | L feed and v26.14.0 binary; full npm bundle P6 |
| JS/TS | native npm/pnpm/Yarn/Bun lockfile, explicit script trust | D npm-ci, exact manager P5–8 |
| Python | existing Python or uv-managed distribution, isolated venv; requires-python/lock | L venv/server; D uv https://docs.astral.sh/uv/concepts/python-versions/ |
| PHP | official ZIP x64 TS/NTS, CRT and extension ABI; composer ext-* and lock | L CLI serve; D https://www.php.net/manual/en/install.windows.manual.php |
| Java | Temurin JDK, scoped JAVA_HOME, Maven/Gradle wrapper | L JDK21 feed; D Spring; actual install P6–8 |
| Go | official ZIP, go.mod/toolchain | L feed, SDK run P6–8 |
| Rust | rustup, MSVC, rust-toolchain/Cargo.lock | L compiler and Tauri check |
| C/C++ | MSVC/LLVM/CMake/Ninja/vcpkg/Conan | C SDK and vendor consent P11 |
| C#/.NET | SDK/global.json/csproj/workload | L channel feed, SDK build P6–8 |
| Dart/Flutter | Flutter ZIP includes Dart, Android SDK/JDK | L archive feeds; Android P11, iOS restricted |
| Kotlin | JDK/Gradle and Android SDK | D Android docs; P11 |
| Swift | official Windows CLI toolchain where supported | C native Apple UI restricted |
| Ruby | RubyInstaller/DevKit/Bundler | C native gems P11 |
| Lua/R/Scala/Elixir/Zig/Perl | upstream Windows distributions, native managers | C catalog only until P11 validated |
## Framework, library, tooling and engine candidates
Grouped rows are dependency patterns, not release-by-release compatibility. Libraries need no standalone server. All exact dependencies and commands must be resolved from selected manifest and upstream release documentation; no arbitrary script execution.
| Candidates | Required tools and runner strategy | Primary source pointers |
|---|---|---|
| React, Vue, Svelte, Redux (library), Vite (tool), Astro | Node, package manager, package.json/lock, trusted project script | https://react.dev/ ; https://vuejs.org/ ; https://svelte.dev/docs ; https://redux.js.org/ ; https://vite.dev/ ; https://docs.astro.build/ |
| Next.js, Nuxt, Angular, SvelteKit, Remix | Node/TS, framework-specific version, trusted dev script | https://nextjs.org/docs/app/getting-started/installation ; https://nuxt.com/docs ; https://angular.dev/reference/versions ; https://svelte.dev/docs/kit ; https://remix.run/docs |
| Express, NestJS, Fastify, Hono | Node or declared runtime, package.json, project start/dev | https://expressjs.com/ ; https://docs.nestjs.com/ ; https://fastify.dev/ ; https://hono.dev/docs/ |
| React Native, Expo, Electron | Node, platform SDK/Android JDK as applicable, build and device tasks | https://reactnative.dev/docs/set-up-your-environment ; https://docs.expo.dev/ ; https://www.electronjs.org/docs/latest |
| Django, Flask, FastAPI, Pyramid, Streamlit | Python/venv, pyproject/requirements, trusted server command; migrations separate | https://docs.djangoproject.com/en/6.0/faq/install/ ; https://flask.palletsprojects.com/ ; https://fastapi.tiangolo.com/ ; https://trypyramid.com/ ; https://docs.streamlit.io/ |
| PyTorch, TensorFlow, Keras, NumPy, pandas | Python + ABI/wheel/CPU/GPU compatibility, native packages, no assumed server | https://pytorch.org/get-started/locally/ ; https://www.tensorflow.org/install ; https://keras.io/ ; https://numpy.org/ ; https://pandas.pydata.org/ |
| Laravel, Symfony, CodeIgniter, Slim, CakePHP | PHP/Composer/ext-*; optional frontend Node, project server/Artisan/spark | https://laravel.com/docs/installation ; https://symfony.com/doc/current/setup.html ; https://codeigniter.com/user_guide/ ; https://www.slimframework.com/docs/ ; https://book.cakephp.org/ |
| Spring Boot, Quarkus, Micronaut, Jakarta EE, Ktor, Jetpack Compose | JDK/Maven/Gradle/Android as required, wrapper/task/vendor server | https://docs.spring.io/spring-boot/system-requirements.html ; https://quarkus.io/guides/ ; https://docs.micronaut.io/ ; https://jakarta.ee/ ; https://ktor.io/docs/ ; https://developer.android.com/compose |
| ASP.NET Core, Blazor, .NET MAUI, Avalonia, Unity (engine) | .NET SDK/workload or editor; csproj, restore/build/run | https://learn.microsoft.com/aspnet/core/ ; https://learn.microsoft.com/dotnet/maui/ ; https://docs.avaloniaui.net/ ; https://unity.com/ |
| Axum, Actix Web, Rocket, Tauri, Bevy | Rust/Cargo/MSVC and native dependencies, cargo run or Tauri dev | https://github.com/tokio-rs/axum ; https://actix.rs/ ; https://rocket.rs/ ; https://v2.tauri.app/ ; https://bevy.org/ |
| Gin, Fiber, Echo, Chi | Go SDK/modules, declared package go run | https://gin-gonic.com/docs/ ; https://docs.gofiber.io/ ; https://echo.labstack.com/ ; https://github.com/go-chi/chi |
| Flutter, SwiftUI, Vapor | Flutter SDK/Dart/Android; Swift toolchain; SwiftUI/Xcode mac restricted | https://docs.flutter.dev/ ; https://developer.apple.com/xcode/ ; https://docs.vapor.codes/ |
| Rails, Sinatra | Ruby/Bundler, native gems/DB, trusted server command | https://guides.rubyonrails.org/ ; https://sinatrarb.com/ |
| Qt, SDL, Unreal (engine), Godot (engine) | compiler/CMake or licensed editor; project-specific build | https://doc.qt.io/ ; https://wiki.libsdl.org/ ; https://dev.epicgames.com/documentation/ ; https://docs.godotengine.org/ |
| LOVE, Shiny, Play, Phoenix, Zig build (tool), Mojolicious | Lua/R/JVM/Elixir/Zig/Perl runtime and native build tools | https://love2d.org/ ; https://shiny.posit.co/ ; https://www.playframework.com/ ; https://hexdocs.pm/phoenix/ ; https://ziglang.org/documentation/ ; https://docs.mojolicious.org/ |
Official docs reviewed for major MVP prerequisites: Next 20.9 minimum in retrieved docs (varies by release); Laravel PHP/Composer + Node/npm or Bun when frontend; Spring Boot 4.2 min JDK17 (release-specific); Django supported Python matrix; React Native native SDK/JDK. Remaining pointers are catalog references, not individually fetched or tested in this pass. Delivery gates require exact-version dependency, license and platform evidence.
## 33 package/SDK/build tool targets
npm, pnpm, Yarn, Bun, Composer, pip, uv, Poetry, Conda, Cargo, rustup, Maven, Gradle, NuGet, MSBuild, Go Modules, RubyGems, Bundler, CocoaPods (mac), SwiftPM, CMake, vcpkg, Conan, Ninja, Dart pub, Android SDK Manager, LuaRocks, sbt, Mix, cpanm, WinGet, Homebrew (mac), Scoop. Native resolver handles transitive dependencies. No universal resolver rewrite.
## Hardware policy
Windows 11 x64 recommended production target; Windows 10 22H2 legacy test host observed, general support ended 2025-10-14 (https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro). No OS change. WebView2/MSVC required for Tauri development; Android Studio requirements https://developer.android.com/studio/install ; Docker virtualization/WSL https://docs.docker.com/desktop/setup/install/windows-install/ . GPU/VRAM model-specific. Unknown is explicit, no made-up universal minimum. Calculate download + extraction + install + staging + safety headroom; preserve user-selected root. P4 native facts, official minimum/recommended vs measured, P12 benchmark on multiple hardware classes. Windows ARM64 native asset or explicitly supported emulation only.
