#![forbid(unsafe_code)]
use reqwest::{blocking::Client, Url};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashSet,
    io::Read,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
mod http_cache;
pub mod observations;
pub mod providers;
mod registry;
pub const MAX_BODY: usize = 24 * 1024 * 1024;
pub const TTL: u64 = 6 * 3600;
pub const RETRY: u64 = 300;
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid catalog or provider response")]
    Invalid,
    #[error("Provider unavailable")]
    Network,
    #[error("Provider rate limited")]
    RateLimited,
    #[error("Local cache unavailable")]
    Cache,
    #[error("Invalid metadata signature")]
    Signature,
}
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub tier: u8,
    pub provider: Option<Provider>,
    pub docs: Option<String>,
    pub language: Option<String>,
    pub requires: Vec<String>,
    pub support: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub schema_version: u32,
    pub revision: String,
    pub entries: Vec<Entry>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    Node,
    Go,
    Flutter,
    Composer,
    Dotnet,
    Jdk,
    Python,
    Php,
    Rust,
    #[serde(rename = "meta_typescript")]
    MetaTypescript,
    #[serde(rename = "meta_react")]
    MetaReact,
    #[serde(rename = "meta_nextjs")]
    MetaNextjs,
    #[serde(rename = "meta_vue")]
    MetaVue,
    #[serde(rename = "meta_nuxt")]
    MetaNuxt,
    #[serde(rename = "meta_angular")]
    MetaAngular,
    #[serde(rename = "meta_svelte")]
    MetaSvelte,
    #[serde(rename = "meta_sveltekit")]
    MetaSveltekit,
    #[serde(rename = "meta_express")]
    MetaExpress,
    #[serde(rename = "meta_nestjs")]
    MetaNestjs,
    #[serde(rename = "meta_astro")]
    MetaAstro,
    #[serde(rename = "meta_remix")]
    MetaRemix,
    #[serde(rename = "meta_fastify")]
    MetaFastify,
    #[serde(rename = "meta_hono")]
    MetaHono,
    #[serde(rename = "meta_react_native")]
    MetaReactNative,
    #[serde(rename = "meta_electron")]
    MetaElectron,
    #[serde(rename = "meta_redux")]
    MetaRedux,
    #[serde(rename = "meta_npm")]
    MetaNpm,
    #[serde(rename = "meta_pnpm")]
    MetaPnpm,
    #[serde(rename = "meta_vite")]
    MetaVite,
    #[serde(rename = "meta_yarn")]
    MetaYarn,
    #[serde(rename = "meta_django")]
    MetaDjango,
    #[serde(rename = "meta_flask")]
    MetaFlask,
    #[serde(rename = "meta_fastapi")]
    MetaFastapi,
    #[serde(rename = "meta_pyramid")]
    MetaPyramid,
    #[serde(rename = "meta_streamlit")]
    MetaStreamlit,
    #[serde(rename = "meta_pytorch")]
    MetaPytorch,
    #[serde(rename = "meta_tensorflow")]
    MetaTensorflow,
    #[serde(rename = "meta_keras")]
    MetaKeras,
    #[serde(rename = "meta_numpy")]
    MetaNumpy,
    #[serde(rename = "meta_pandas")]
    MetaPandas,
    #[serde(rename = "meta_pip")]
    MetaPip,
    #[serde(rename = "meta_uv")]
    MetaUv,
    #[serde(rename = "meta_poetry")]
    MetaPoetry,
    #[serde(rename = "meta_conan")]
    MetaConan,
    #[serde(rename = "meta_laravel")]
    MetaLaravel,
    #[serde(rename = "meta_symfony")]
    MetaSymfony,
    #[serde(rename = "meta_codeigniter")]
    MetaCodeigniter,
    #[serde(rename = "meta_slim")]
    MetaSlim,
    #[serde(rename = "meta_cakephp")]
    MetaCakephp,
    #[serde(rename = "meta_axum")]
    MetaAxum,
    #[serde(rename = "meta_actix_web")]
    MetaActixWeb,
    #[serde(rename = "meta_rocket")]
    MetaRocket,
    #[serde(rename = "meta_tauri")]
    MetaTauri,
    #[serde(rename = "meta_bevy")]
    MetaBevy,
    #[serde(rename = "meta_rails")]
    MetaRails,
    #[serde(rename = "meta_sinatra")]
    MetaSinatra,
    #[serde(rename = "meta_bundler")]
    MetaBundler,
    #[serde(rename = "meta_cocoapods")]
    MetaCocoapods,
    #[serde(rename = "meta_bun")]
    MetaBun,
    #[serde(rename = "meta_rustup")]
    MetaRustup,
    #[serde(rename = "meta_mise")]
    MetaMise,
    #[serde(rename = "meta_fnm")]
    MetaFnm,
    #[serde(rename = "meta_nvm")]
    MetaNvm,
    #[serde(rename = "meta_volta")]
    MetaVolta,
    #[serde(rename = "meta_pyenv")]
    MetaPyenv,
    #[serde(rename = "meta_winget")]
    MetaWinget,
    #[serde(rename = "meta_homebrew")]
    MetaHomebrew,
    #[serde(rename = "meta_scoop")]
    MetaScoop,
    #[serde(rename = "meta_cmake")]
    MetaCmake,
    #[serde(rename = "meta_ninja")]
    MetaNinja,
    #[serde(rename = "meta_vcpkg")]
    MetaVcpkg,
    #[serde(rename = "meta_gradle")]
    MetaGradle,
    #[serde(rename = "meta_godot")]
    MetaGodot,
    #[serde(rename = "meta_sdl")]
    MetaSdl,
    #[serde(rename = "meta_powershell")]
    MetaPowershell,
    #[serde(rename = "meta_podman")]
    MetaPodman,
    #[serde(rename = "meta_redis")]
    MetaRedis,
    #[serde(rename = "meta_elixir")]
    MetaElixir,
    #[serde(rename = "meta_kotlin")]
    MetaKotlin,
    #[serde(rename = "meta_spring_boot")]
    MetaSpringBoot,
    #[serde(rename = "meta_quarkus")]
    MetaQuarkus,
    #[serde(rename = "meta_micronaut")]
    MetaMicronaut,
    #[serde(rename = "meta_jakarta_ee")]
    MetaJakartaEe,
    #[serde(rename = "meta_ktor")]
    MetaKtor,
    #[serde(rename = "meta_maven")]
    MetaMaven,
    #[serde(rename = "meta_sbt")]
    MetaSbt,
    #[serde(rename = "meta_asp_net_core")]
    MetaAspNetCore,
    #[serde(rename = "meta_blazor")]
    MetaBlazor,
    #[serde(rename = "meta_net_maui")]
    MetaNetMaui,
    #[serde(rename = "meta_avalonia")]
    MetaAvalonia,
    #[serde(rename = "meta_nuget")]
    MetaNuget,
    #[serde(rename = "meta_msbuild")]
    MetaMsbuild,
    #[serde(rename = "meta_gin")]
    MetaGin,
    #[serde(rename = "meta_fiber")]
    MetaFiber,
    #[serde(rename = "meta_echo")]
    MetaEcho,
    #[serde(rename = "meta_chi")]
    MetaChi,
    #[serde(rename = "meta_vapor")]
    MetaVapor,
    #[serde(rename = "meta_play")]
    MetaPlay,
    #[serde(rename = "meta_phoenix")]
    MetaPhoenix,
    #[serde(rename = "meta_shiny")]
    MetaShiny,
    #[serde(rename = "meta_conda")]
    MetaConda,
    #[serde(rename = "meta_rubygems")]
    MetaRubygems,
    #[serde(rename = "meta_erlang_otp")]
    MetaErlangOtp,
    #[serde(rename = "meta_sdkman")]
    MetaSdkman,
    #[serde(rename = "meta_mariadb")]
    MetaMariadb,
    #[serde(rename = "meta_sqlite")]
    MetaSqlite,
    #[serde(rename = "meta_mongodb")]
    MetaMongodb,
    #[serde(rename = "meta_postgresql")]
    MetaPostgresql,
    #[serde(rename = "meta_nginx")]
    MetaNginx,
    #[serde(rename = "meta_apache")]
    MetaApache,
}
impl Provider {
    pub const ALL: [Self; 110] = [
        Self::Node,
        Self::Go,
        Self::Flutter,
        Self::Composer,
        Self::Dotnet,
        Self::Jdk,
        Self::Python,
        Self::Php,
        Self::Rust,
        Self::MetaTypescript,
        Self::MetaReact,
        Self::MetaNextjs,
        Self::MetaVue,
        Self::MetaNuxt,
        Self::MetaAngular,
        Self::MetaSvelte,
        Self::MetaSveltekit,
        Self::MetaExpress,
        Self::MetaNestjs,
        Self::MetaAstro,
        Self::MetaRemix,
        Self::MetaFastify,
        Self::MetaHono,
        Self::MetaReactNative,
        Self::MetaElectron,
        Self::MetaRedux,
        Self::MetaNpm,
        Self::MetaPnpm,
        Self::MetaVite,
        Self::MetaYarn,
        Self::MetaDjango,
        Self::MetaFlask,
        Self::MetaFastapi,
        Self::MetaPyramid,
        Self::MetaStreamlit,
        Self::MetaPytorch,
        Self::MetaTensorflow,
        Self::MetaKeras,
        Self::MetaNumpy,
        Self::MetaPandas,
        Self::MetaPip,
        Self::MetaUv,
        Self::MetaPoetry,
        Self::MetaConan,
        Self::MetaLaravel,
        Self::MetaSymfony,
        Self::MetaCodeigniter,
        Self::MetaSlim,
        Self::MetaCakephp,
        Self::MetaAxum,
        Self::MetaActixWeb,
        Self::MetaRocket,
        Self::MetaTauri,
        Self::MetaBevy,
        Self::MetaRails,
        Self::MetaSinatra,
        Self::MetaBundler,
        Self::MetaCocoapods,
        Self::MetaBun,
        Self::MetaRustup,
        Self::MetaMise,
        Self::MetaFnm,
        Self::MetaNvm,
        Self::MetaVolta,
        Self::MetaPyenv,
        Self::MetaWinget,
        Self::MetaHomebrew,
        Self::MetaScoop,
        Self::MetaCmake,
        Self::MetaNinja,
        Self::MetaVcpkg,
        Self::MetaGradle,
        Self::MetaGodot,
        Self::MetaSdl,
        Self::MetaPowershell,
        Self::MetaPodman,
        Self::MetaRedis,
        Self::MetaElixir,
        Self::MetaKotlin,
        Self::MetaSpringBoot,
        Self::MetaQuarkus,
        Self::MetaMicronaut,
        Self::MetaJakartaEe,
        Self::MetaKtor,
        Self::MetaMaven,
        Self::MetaSbt,
        Self::MetaAspNetCore,
        Self::MetaBlazor,
        Self::MetaNetMaui,
        Self::MetaAvalonia,
        Self::MetaNuget,
        Self::MetaMsbuild,
        Self::MetaGin,
        Self::MetaFiber,
        Self::MetaEcho,
        Self::MetaChi,
        Self::MetaVapor,
        Self::MetaPlay,
        Self::MetaPhoenix,
        Self::MetaShiny,
        Self::MetaConda,
        Self::MetaRubygems,
        Self::MetaErlangOtp,
        Self::MetaSdkman,
        Self::MetaMariadb,
        Self::MetaSqlite,
        Self::MetaMongodb,
        Self::MetaPostgresql,
        Self::MetaNginx,
        Self::MetaApache,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Node => "node",
            Self::Go => "go",
            Self::Flutter => "flutter",
            Self::Composer => "composer",
            Self::Dotnet => "dotnet",
            Self::Jdk => "jdk",
            Self::Python => "python",
            Self::Php => "php",
            Self::Rust => "rust",
            Self::MetaTypescript => "meta_typescript",
            Self::MetaReact => "meta_react",
            Self::MetaNextjs => "meta_nextjs",
            Self::MetaVue => "meta_vue",
            Self::MetaNuxt => "meta_nuxt",
            Self::MetaAngular => "meta_angular",
            Self::MetaSvelte => "meta_svelte",
            Self::MetaSveltekit => "meta_sveltekit",
            Self::MetaExpress => "meta_express",
            Self::MetaNestjs => "meta_nestjs",
            Self::MetaAstro => "meta_astro",
            Self::MetaRemix => "meta_remix",
            Self::MetaFastify => "meta_fastify",
            Self::MetaHono => "meta_hono",
            Self::MetaReactNative => "meta_react_native",
            Self::MetaElectron => "meta_electron",
            Self::MetaRedux => "meta_redux",
            Self::MetaNpm => "meta_npm",
            Self::MetaPnpm => "meta_pnpm",
            Self::MetaVite => "meta_vite",
            Self::MetaYarn => "meta_yarn",
            Self::MetaDjango => "meta_django",
            Self::MetaFlask => "meta_flask",
            Self::MetaFastapi => "meta_fastapi",
            Self::MetaPyramid => "meta_pyramid",
            Self::MetaStreamlit => "meta_streamlit",
            Self::MetaPytorch => "meta_pytorch",
            Self::MetaTensorflow => "meta_tensorflow",
            Self::MetaKeras => "meta_keras",
            Self::MetaNumpy => "meta_numpy",
            Self::MetaPandas => "meta_pandas",
            Self::MetaPip => "meta_pip",
            Self::MetaUv => "meta_uv",
            Self::MetaPoetry => "meta_poetry",
            Self::MetaConan => "meta_conan",
            Self::MetaLaravel => "meta_laravel",
            Self::MetaSymfony => "meta_symfony",
            Self::MetaCodeigniter => "meta_codeigniter",
            Self::MetaSlim => "meta_slim",
            Self::MetaCakephp => "meta_cakephp",
            Self::MetaAxum => "meta_axum",
            Self::MetaActixWeb => "meta_actix_web",
            Self::MetaRocket => "meta_rocket",
            Self::MetaTauri => "meta_tauri",
            Self::MetaBevy => "meta_bevy",
            Self::MetaRails => "meta_rails",
            Self::MetaSinatra => "meta_sinatra",
            Self::MetaBundler => "meta_bundler",
            Self::MetaCocoapods => "meta_cocoapods",
            Self::MetaBun => "meta_bun",
            Self::MetaRustup => "meta_rustup",
            Self::MetaMise => "meta_mise",
            Self::MetaFnm => "meta_fnm",
            Self::MetaNvm => "meta_nvm",
            Self::MetaVolta => "meta_volta",
            Self::MetaPyenv => "meta_pyenv",
            Self::MetaWinget => "meta_winget",
            Self::MetaHomebrew => "meta_homebrew",
            Self::MetaScoop => "meta_scoop",
            Self::MetaCmake => "meta_cmake",
            Self::MetaNinja => "meta_ninja",
            Self::MetaVcpkg => "meta_vcpkg",
            Self::MetaGradle => "meta_gradle",
            Self::MetaGodot => "meta_godot",
            Self::MetaSdl => "meta_sdl",
            Self::MetaPowershell => "meta_powershell",
            Self::MetaPodman => "meta_podman",
            Self::MetaRedis => "meta_redis",
            Self::MetaElixir => "meta_elixir",
            Self::MetaKotlin => "meta_kotlin",
            Self::MetaSpringBoot => "meta_spring_boot",
            Self::MetaQuarkus => "meta_quarkus",
            Self::MetaMicronaut => "meta_micronaut",
            Self::MetaJakartaEe => "meta_jakarta_ee",
            Self::MetaKtor => "meta_ktor",
            Self::MetaMaven => "meta_maven",
            Self::MetaSbt => "meta_sbt",
            Self::MetaAspNetCore => "meta_asp_net_core",
            Self::MetaBlazor => "meta_blazor",
            Self::MetaNetMaui => "meta_net_maui",
            Self::MetaAvalonia => "meta_avalonia",
            Self::MetaNuget => "meta_nuget",
            Self::MetaMsbuild => "meta_msbuild",
            Self::MetaGin => "meta_gin",
            Self::MetaFiber => "meta_fiber",
            Self::MetaEcho => "meta_echo",
            Self::MetaChi => "meta_chi",
            Self::MetaVapor => "meta_vapor",
            Self::MetaPlay => "meta_play",
            Self::MetaPhoenix => "meta_phoenix",
            Self::MetaShiny => "meta_shiny",
            Self::MetaConda => "meta_conda",
            Self::MetaRubygems => "meta_rubygems",
            Self::MetaErlangOtp => "meta_erlang_otp",
            Self::MetaSdkman => "meta_sdkman",
            Self::MetaMariadb => "meta_mariadb",
            Self::MetaSqlite => "meta_sqlite",
            Self::MetaMongodb => "meta_mongodb",
            Self::MetaPostgresql => "meta_postgresql",
            Self::MetaNginx => "meta_nginx",
            Self::MetaApache => "meta_apache",
        }
    }
    pub fn source(self) -> &'static str {
        match self{Self::Node=>"https://nodejs.org/dist/index.json",Self::Go=>"https://go.dev/dl/?mode=json&include=all",Self::Flutter=>"https://storage.googleapis.com/flutter_infra_release/releases/releases_windows.json",Self::Composer=>"https://getcomposer.org/versions",Self::Dotnet=>"https://builds.dotnet.microsoft.com/dotnet/release-metadata/releases-index.json",Self::Jdk=>"https://api.adoptium.net/v3/info/available_releases",Self::Python=>"https://www.python.org/api/v2/downloads/release/?limit=1000",Self::Php=>"https://www.php.net/releases/index.php?json&max=5",Self::Rust=>"https://static.rust-lang.org/dist/channel-rust-stable.toml",
Self::MetaTypescript => "https://registry.npmjs.org/typescript",
Self::MetaReact => "https://registry.npmjs.org/react",
Self::MetaNextjs => "https://registry.npmjs.org/next/latest",
Self::MetaVue => "https://registry.npmjs.org/vue",
Self::MetaNuxt => "https://registry.npmjs.org/nuxt",
Self::MetaAngular => "https://registry.npmjs.org/@angular%2fcore",
Self::MetaSvelte => "https://registry.npmjs.org/svelte",
Self::MetaSveltekit => "https://registry.npmjs.org/@sveltejs%2fkit",
Self::MetaExpress => "https://registry.npmjs.org/express",
Self::MetaNestjs => "https://registry.npmjs.org/@nestjs%2fcore",
Self::MetaAstro => "https://registry.npmjs.org/astro",
Self::MetaRemix => "https://registry.npmjs.org/@remix-run%2freact",
Self::MetaFastify => "https://registry.npmjs.org/fastify",
Self::MetaHono => "https://registry.npmjs.org/hono",
Self::MetaReactNative => "https://registry.npmjs.org/react-native",
Self::MetaElectron => "https://registry.npmjs.org/electron",
Self::MetaRedux => "https://registry.npmjs.org/redux",
Self::MetaNpm => "https://registry.npmjs.org/npm",
Self::MetaPnpm => "https://registry.npmjs.org/pnpm",
Self::MetaVite => "https://registry.npmjs.org/vite",
Self::MetaYarn => "https://registry.npmjs.org/@yarnpkg%2fcli-dist",
Self::MetaDjango => "https://pypi.org/pypi/Django/json",
Self::MetaFlask => "https://pypi.org/pypi/Flask/json",
Self::MetaFastapi => "https://pypi.org/pypi/fastapi/json",
Self::MetaPyramid => "https://pypi.org/pypi/Pyramid/json",
Self::MetaStreamlit => "https://pypi.org/pypi/streamlit/json",
Self::MetaPytorch => "https://pypi.org/pypi/torch/json",
Self::MetaTensorflow => "https://pypi.org/pypi/tensorflow/json",
Self::MetaKeras => "https://pypi.org/pypi/keras/json",
Self::MetaNumpy => "https://pypi.org/pypi/numpy/json",
Self::MetaPandas => "https://pypi.org/pypi/pandas/json",
Self::MetaPip => "https://pypi.org/pypi/pip/json",
Self::MetaUv => "https://pypi.org/pypi/uv/json",
Self::MetaPoetry => "https://pypi.org/pypi/poetry/json",
Self::MetaConan => "https://pypi.org/pypi/conan/json",
Self::MetaLaravel => "https://repo.packagist.org/p2/laravel/framework.json",
Self::MetaSymfony => "https://repo.packagist.org/p2/symfony/symfony.json",
Self::MetaCodeigniter => "https://repo.packagist.org/p2/codeigniter4/framework.json",
Self::MetaSlim => "https://repo.packagist.org/p2/slim/slim.json",
Self::MetaCakephp => "https://repo.packagist.org/p2/cakephp/cakephp.json",
Self::MetaAxum => "https://crates.io/api/v1/crates/axum/versions",
Self::MetaActixWeb => "https://crates.io/api/v1/crates/actix-web/versions",
Self::MetaRocket => "https://crates.io/api/v1/crates/rocket/versions",
Self::MetaTauri => "https://crates.io/api/v1/crates/tauri/versions",
Self::MetaBevy => "https://crates.io/api/v1/crates/bevy/versions",
Self::MetaRails => "https://rubygems.org/api/v1/versions/rails.json",
Self::MetaSinatra => "https://rubygems.org/api/v1/versions/sinatra.json",
Self::MetaBundler => "https://rubygems.org/api/v1/versions/bundler.json",
Self::MetaCocoapods => "https://rubygems.org/api/v1/versions/cocoapods.json",
Self::MetaBun => "https://api.github.com/repos/oven-sh/bun/releases?per_page=100",
Self::MetaRustup => "https://api.github.com/repos/rust-lang/rustup/tags?per_page=100",
Self::MetaMise => "https://api.github.com/repos/jdx/mise/releases?per_page=100",
Self::MetaFnm => "https://api.github.com/repos/Schniz/fnm/releases?per_page=100",
Self::MetaNvm => "https://api.github.com/repos/nvm-sh/nvm/releases?per_page=100",
Self::MetaVolta => "https://api.github.com/repos/volta-cli/volta/releases?per_page=100",
Self::MetaPyenv => "https://api.github.com/repos/pyenv/pyenv/releases?per_page=100",
Self::MetaWinget => "https://api.github.com/repos/microsoft/winget-cli/releases?per_page=100",
Self::MetaHomebrew => "https://api.github.com/repos/Homebrew/brew/releases?per_page=100",
Self::MetaScoop => "https://api.github.com/repos/ScoopInstaller/Scoop/releases?per_page=100",
Self::MetaCmake => "https://api.github.com/repos/Kitware/CMake/releases?per_page=100",
Self::MetaNinja => "https://api.github.com/repos/ninja-build/ninja/releases?per_page=100",
Self::MetaVcpkg => "https://api.github.com/repos/microsoft/vcpkg/releases?per_page=100",
Self::MetaGradle => "https://api.github.com/repos/gradle/gradle/releases?per_page=100",
Self::MetaGodot => "https://api.github.com/repos/godotengine/godot/releases?per_page=100",
Self::MetaSdl => "https://api.github.com/repos/libsdl-org/SDL/releases?per_page=100",
Self::MetaPowershell => "https://api.github.com/repos/PowerShell/PowerShell/releases?per_page=100",
Self::MetaPodman => "https://api.github.com/repos/containers/podman/releases?per_page=20",
Self::MetaRedis => "https://api.github.com/repos/redis/redis/releases?per_page=100",
Self::MetaElixir => "https://api.github.com/repos/elixir-lang/elixir/releases?per_page=100",
Self::MetaKotlin => "https://api.github.com/repos/JetBrains/kotlin/releases?per_page=100",
Self::MetaSpringBoot => "https://repo.maven.apache.org/maven2/org/springframework/boot/spring-boot/maven-metadata.xml",
Self::MetaQuarkus => "https://repo.maven.apache.org/maven2/io/quarkus/quarkus-core/maven-metadata.xml",
Self::MetaMicronaut => "https://repo.maven.apache.org/maven2/io/micronaut/micronaut-core/maven-metadata.xml",
Self::MetaJakartaEe => "https://repo.maven.apache.org/maven2/jakarta/platform/jakarta.jakartaee-api/maven-metadata.xml",
Self::MetaKtor => "https://repo.maven.apache.org/maven2/io/ktor/ktor-server-core/maven-metadata.xml",
Self::MetaMaven => "https://repo.maven.apache.org/maven2/org/apache/maven/maven-core/maven-metadata.xml",
Self::MetaSbt => "https://repo.maven.apache.org/maven2/org/scala-sbt/sbt/maven-metadata.xml",
Self::MetaAspNetCore => "https://api.nuget.org/v3-flatcontainer/microsoft.aspnetcore.app.ref/index.json",
Self::MetaBlazor => "https://api.nuget.org/v3-flatcontainer/microsoft.aspnetcore.components.web/index.json",
Self::MetaNetMaui => "https://api.nuget.org/v3-flatcontainer/microsoft.maui.controls/index.json",
Self::MetaAvalonia => "https://api.nuget.org/v3-flatcontainer/avalonia/index.json",
Self::MetaNuget => "https://api.nuget.org/v3-flatcontainer/nuget.commandline/index.json",
Self::MetaMsbuild => "https://api.nuget.org/v3-flatcontainer/microsoft.build/index.json",
Self::MetaGin => "https://proxy.golang.org/github.com/gin-gonic/gin/@v/list",
Self::MetaFiber => "https://api.github.com/repos/gofiber/fiber/releases?per_page=50",
Self::MetaEcho => "https://proxy.golang.org/github.com/labstack/echo/v4/@v/list",
Self::MetaChi => "https://proxy.golang.org/github.com/go-chi/chi/v5/@v/list",
Self::MetaVapor => "https://api.github.com/repos/vapor/vapor/releases?per_page=50",
Self::MetaPlay => "https://api.github.com/repos/playframework/playframework/releases?per_page=50",
Self::MetaPhoenix => "https://hex.pm/api/packages/phoenix",
Self::MetaShiny => "https://api.github.com/repos/rstudio/shiny/releases?per_page=50",
Self::MetaConda => "https://api.github.com/repos/conda/conda/releases?per_page=50",
Self::MetaRubygems => "https://api.github.com/repos/rubygems/rubygems/releases?per_page=50",
Self::MetaErlangOtp => "https://api.github.com/repos/erlang/otp/releases?per_page=50",
Self::MetaSdkman => "https://api.github.com/repos/sdkman/sdkman-cli/releases?per_page=50",
Self::MetaMariadb => "https://api.github.com/repos/MariaDB/server/tags?per_page=100",
Self::MetaSqlite => "https://api.github.com/repos/sqlite/sqlite/tags?per_page=100",
Self::MetaMongodb => "https://api.github.com/repos/mongodb/mongo/tags?per_page=100",
Self::MetaPostgresql => "https://api.github.com/repos/postgres/postgres/tags?per_page=100",
Self::MetaNginx => "https://api.github.com/repos/nginx/nginx/tags?per_page=100",
Self::MetaApache => "https://api.github.com/repos/apache/httpd/tags?per_page=100",

}
    }
    pub fn registry(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::MetaTypescript => Some(("npm", "typescript")),
            Self::MetaReact => Some(("npm", "react")),
            Self::MetaNextjs => Some(("npm_latest", "next")),
            Self::MetaVue => Some(("npm", "vue")),
            Self::MetaNuxt => Some(("npm", "nuxt")),
            Self::MetaAngular => Some(("npm", "@angular/core")),
            Self::MetaSvelte => Some(("npm", "svelte")),
            Self::MetaSveltekit => Some(("npm", "@sveltejs/kit")),
            Self::MetaExpress => Some(("npm", "express")),
            Self::MetaNestjs => Some(("npm", "@nestjs/core")),
            Self::MetaAstro => Some(("npm", "astro")),
            Self::MetaRemix => Some(("npm", "@remix-run/react")),
            Self::MetaFastify => Some(("npm", "fastify")),
            Self::MetaHono => Some(("npm", "hono")),
            Self::MetaReactNative => Some(("npm", "react-native")),
            Self::MetaElectron => Some(("npm", "electron")),
            Self::MetaRedux => Some(("npm", "redux")),
            Self::MetaNpm => Some(("npm", "npm")),
            Self::MetaPnpm => Some(("npm", "pnpm")),
            Self::MetaVite => Some(("npm", "vite")),
            Self::MetaYarn => Some(("npm", "@yarnpkg/cli-dist")),
            Self::MetaDjango => Some(("pypi", "Django")),
            Self::MetaFlask => Some(("pypi", "Flask")),
            Self::MetaFastapi => Some(("pypi", "fastapi")),
            Self::MetaPyramid => Some(("pypi", "Pyramid")),
            Self::MetaStreamlit => Some(("pypi", "streamlit")),
            Self::MetaPytorch => Some(("pypi", "torch")),
            Self::MetaTensorflow => Some(("pypi", "tensorflow")),
            Self::MetaKeras => Some(("pypi", "keras")),
            Self::MetaNumpy => Some(("pypi", "numpy")),
            Self::MetaPandas => Some(("pypi", "pandas")),
            Self::MetaPip => Some(("pypi", "pip")),
            Self::MetaUv => Some(("pypi", "uv")),
            Self::MetaPoetry => Some(("pypi", "poetry")),
            Self::MetaConan => Some(("pypi", "conan")),
            Self::MetaLaravel => Some(("packagist", "laravel/framework")),
            Self::MetaSymfony => Some(("packagist", "symfony/symfony")),
            Self::MetaCodeigniter => Some(("packagist", "codeigniter4/framework")),
            Self::MetaSlim => Some(("packagist", "slim/slim")),
            Self::MetaCakephp => Some(("packagist", "cakephp/cakephp")),
            Self::MetaAxum => Some(("crates", "axum")),
            Self::MetaActixWeb => Some(("crates", "actix-web")),
            Self::MetaRocket => Some(("crates", "rocket")),
            Self::MetaTauri => Some(("crates", "tauri")),
            Self::MetaBevy => Some(("crates", "bevy")),
            Self::MetaRails => Some(("rubygems", "rails")),
            Self::MetaSinatra => Some(("rubygems", "sinatra")),
            Self::MetaBundler => Some(("rubygems", "bundler")),
            Self::MetaCocoapods => Some(("rubygems", "cocoapods")),
            Self::MetaBun => Some(("github", "oven-sh/bun")),
            Self::MetaRustup => Some(("github_tags", "rust-lang/rustup")),
            Self::MetaMise => Some(("github", "jdx/mise")),
            Self::MetaFnm => Some(("github", "Schniz/fnm")),
            Self::MetaNvm => Some(("github", "nvm-sh/nvm")),
            Self::MetaVolta => Some(("github", "volta-cli/volta")),
            Self::MetaPyenv => Some(("github", "pyenv/pyenv")),
            Self::MetaWinget => Some(("github", "microsoft/winget-cli")),
            Self::MetaHomebrew => Some(("github", "Homebrew/brew")),
            Self::MetaScoop => Some(("github", "ScoopInstaller/Scoop")),
            Self::MetaCmake => Some(("github", "Kitware/CMake")),
            Self::MetaNinja => Some(("github", "ninja-build/ninja")),
            Self::MetaVcpkg => Some(("github", "microsoft/vcpkg")),
            Self::MetaGradle => Some(("github", "gradle/gradle")),
            Self::MetaGodot => Some(("github", "godotengine/godot")),
            Self::MetaSdl => Some(("github", "libsdl-org/SDL")),
            Self::MetaPowershell => Some(("github", "PowerShell/PowerShell")),
            Self::MetaPodman => Some(("github", "containers/podman")),
            Self::MetaRedis => Some(("github", "redis/redis")),
            Self::MetaElixir => Some(("github", "elixir-lang/elixir")),
            Self::MetaKotlin => Some(("github", "JetBrains/kotlin")),
            Self::MetaSpringBoot => Some(("maven", "org/springframework/boot/spring-boot")),
            Self::MetaQuarkus => Some(("maven", "io/quarkus/quarkus-core")),
            Self::MetaMicronaut => Some(("maven", "io/micronaut/micronaut-core")),
            Self::MetaJakartaEe => Some(("maven", "jakarta/platform/jakarta.jakartaee-api")),
            Self::MetaKtor => Some(("maven", "io/ktor/ktor-server-core")),
            Self::MetaMaven => Some(("maven", "org/apache/maven/maven-core")),
            Self::MetaSbt => Some(("maven", "org/scala-sbt/sbt")),
            Self::MetaAspNetCore => Some(("nuget", "microsoft.aspnetcore.app.ref")),
            Self::MetaBlazor => Some(("nuget", "microsoft.aspnetcore.components.web")),
            Self::MetaNetMaui => Some(("nuget", "microsoft.maui.controls")),
            Self::MetaAvalonia => Some(("nuget", "avalonia")),
            Self::MetaNuget => Some(("nuget", "nuget.commandline")),
            Self::MetaMsbuild => Some(("nuget", "microsoft.build")),
            Self::MetaGin => Some(("go", "github.com/gin-gonic/gin")),
            Self::MetaFiber => Some(("github", "gofiber/fiber")),
            Self::MetaEcho => Some(("go", "github.com/labstack/echo/v4")),
            Self::MetaChi => Some(("go", "github.com/go-chi/chi/v5")),
            Self::MetaVapor => Some(("github", "vapor/vapor")),
            Self::MetaPlay => Some(("github", "playframework/playframework")),
            Self::MetaPhoenix => Some(("hex", "phoenix")),
            Self::MetaShiny => Some(("github", "rstudio/shiny")),
            Self::MetaConda => Some(("github", "conda/conda")),
            Self::MetaRubygems => Some(("github", "rubygems/rubygems")),
            Self::MetaErlangOtp => Some(("github", "erlang/otp")),
            Self::MetaSdkman => Some(("github", "sdkman/sdkman-cli")),
            Self::MetaMariadb => Some(("github_tags", "MariaDB/server")),
            Self::MetaSqlite => Some(("github_tags", "sqlite/sqlite")),
            Self::MetaMongodb => Some(("github_tags", "mongodb/mongo")),
            Self::MetaPostgresql => Some(("github_tags", "postgres/postgres")),
            Self::MetaNginx => Some(("github_tags", "nginx/nginx")),
            Self::MetaApache => Some(("github_tags", "apache/httpd")),

            _ => None,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    Stable,
    Lts,
    Preview,
    Beta,
    Rc,
    Alpha,
    Dev,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub os: String,
    pub arch: String,
    pub url: String,
    pub size: Option<u64>,
    pub checksum: Option<String>,
    pub checksum_url: Option<String>,
    pub signature_url: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub version: String,
    pub channel: Channel,
    pub date: Option<String>,
    pub eol: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub requirements: std::collections::BTreeMap<String, String>,
    pub assets: Vec<Asset>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub schema_version: u32,
    pub provider: Provider,
    pub source: String,
    pub fetched_at: u64,
    pub releases: Vec<Release>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct View {
    pub provider: Provider,
    pub status: String,
    pub error: Option<String>,
    pub snapshot: Option<Snapshot>,
    pub retry_at: Option<u64>,
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}
fn safe_https(s: &str) -> bool {
    Url::parse(s).is_ok_and(|u| {
        u.scheme() == "https"
            && u.host_str().is_some()
            && u.username().is_empty()
            && u.password().is_none()
            && u.port().is_none()
            && u.fragment().is_none()
    })
}
pub fn catalog() -> Result<Catalog> {
    parse_catalog(include_str!("../../../catalog/catalog-v1.json"))
}
pub fn parse_catalog(raw: &str) -> Result<Catalog> {
    if raw.len() > MAX_BODY {
        return Err(Error::Invalid);
    }
    let c: Catalog = serde_json::from_str(raw).map_err(|_| Error::Invalid)?;
    if c.schema_version != 1
        || c.entries.is_empty()
        || c.entries.len() > 2000
        || c.revision.len() > 64
    {
        return Err(Error::Invalid);
    }
    let mut ids = HashSet::new();
    let kinds = [
        "language",
        "framework",
        "library",
        "engine",
        "package_manager",
        "build_tool",
        "sdk",
        "runtime",
        "version_manager",
        "service",
        "cloud",
        "markup",
        "query_language",
        "shell",
    ];
    for e in &c.entries {
        if !valid_id(&e.id)
            || !ids.insert(e.id.as_str())
            || e.name.is_empty()
            || e.name.len() > 100
            || !kinds.contains(&e.kind.as_str())
            || !(1..=3).contains(&e.tier)
            || e.docs.as_ref().is_some_and(|u| !safe_https(u))
            || e.support
                != if e.provider.is_some() {
                    "live_metadata"
                } else {
                    "catalog_only"
                }
        {
            return Err(Error::Invalid);
        }
    }
    for e in &c.entries {
        if e.requires
            .iter()
            .any(|r| r == &e.id || !ids.contains(r.as_str()))
            || e.language
                .as_ref()
                .is_some_and(|r| !c.entries.iter().any(|x| &x.id == r && x.kind == "language"))
        {
            return Err(Error::Invalid);
        }
    }
    Ok(c)
}
pub fn verify_signed_catalog(
    raw: &[u8],
    signature: &[u8; 64],
    public_key: &[u8; 32],
) -> Result<Catalog> {
    use ed25519_dalek::{Signature, VerifyingKey};
    let key = VerifyingKey::from_bytes(public_key).map_err(|_| Error::Signature)?;
    key.verify_strict(raw, &Signature::from_bytes(signature))
        .map_err(|_| Error::Signature)?;
    parse_catalog(std::str::from_utf8(raw).map_err(|_| Error::Invalid)?)
}
pub fn allowed(p: Provider, url: &str, asset: bool) -> bool {
    if !safe_https(url) {
        return false;
    }
    let u = Url::parse(url).unwrap();
    let host = u.host_str().unwrap_or("");
    let path = u.path();
    match p {
        Provider::Node => {
            (host == "nodejs.org" && path.starts_with("/dist/"))
                || (!asset
                    && host == "raw.githubusercontent.com"
                    && path == "/nodejs/Release/main/schedule.json")
        }
        Provider::Go => {
            host == "go.dev" && path.starts_with("/dl/")
                || asset && host == "dl.google.com" && path.starts_with("/go/")
        }
        Provider::Flutter => {
            host == "storage.googleapis.com" && path.starts_with("/flutter_infra_release/releases/")
        }
        Provider::Composer => {
            host == "getcomposer.org"
                && (path == "/versions"
                    || path == "/composer.phar"
                    || path.starts_with("/download/"))
                || (!asset
                    && host == "api.github.com"
                    && path == "/repos/composer/composer/releases")
                || (asset
                    && host == "github.com"
                    && path.starts_with("/composer/composer/releases/download/"))
        }
        Provider::Dotnet => {
            host == "builds.dotnet.microsoft.com" && path.starts_with("/dotnet/")
                || asset
                    && (host == "download.visualstudio.microsoft.com"
                        || host == "download.microsoft.com")
                || asset
                    && host == "dotnetcli.blob.core.windows.net"
                    && path.starts_with("/dotnet/")
        }
        Provider::Jdk => {
            host == "api.adoptium.net" && path.starts_with("/v3/")
                || asset && host == "github.com" && path.starts_with("/adoptium/")
        }
        Provider::Python => {
            host == "www.python.org"
                && (path.starts_with("/api/v2/downloads/") || path.starts_with("/ftp/python/"))
        }
        Provider::Php => {
            host == "www.php.net"
                && (path.starts_with("/releases/") || path.starts_with("/distributions/"))
                || host == "windows.php.net" && path.starts_with("/downloads/releases/")
                || host == "downloads.php.net" && path.starts_with("/~windows/releases/")
        }
        Provider::Rust => host == "static.rust-lang.org" && path.starts_with("/dist/"),
        _ => !asset && url == p.source(),
    }
}
pub fn validate_snapshot(s: &Snapshot) -> Result<()> {
    if s.schema_version != 1
        || s.source != s.provider.source()
        || s.releases.is_empty()
        || s.releases.len() > 10000
    {
        return Err(Error::Invalid);
    }
    for r in &s.releases {
        if r.version.is_empty()
            || r.version.len() > 100
            || !r
                .version
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".-+_ !".contains(&c))
            || r.requirements.len() > 40
            || r.requirements.iter().any(|(k, v)| {
                k.len() > 100
                    || v.len() > 200
                    || k.chars().any(char::is_control)
                    || v.chars().any(char::is_control)
            })
            || r.assets.len() > 100
            || r.date.as_ref().is_some_and(|d| d.len() > 50)
            || r.eol.as_ref().is_some_and(|d| d.len() > 50)
            || r.notes.as_ref().is_some_and(|n| !safe_https(n))
        {
            return Err(Error::Invalid);
        }
        for a in &r.assets {
            if !["windows", "macos", "any"].contains(&a.os.as_str())
                || !["x64", "arm64", "x86", "any", "unknown"].contains(&a.arch.as_str())
                || !allowed(s.provider, &a.url, true)
                || a.checksum.as_ref().is_some_and(|x| {
                    !(x.len() == 64 || x.len() == 128) || !x.bytes().all(|b| b.is_ascii_hexdigit())
                })
                || a.checksum_url
                    .as_ref()
                    .is_some_and(|u| !allowed(s.provider, u, true))
                || a.signature_url
                    .as_ref()
                    .is_some_and(|u| !allowed(s.provider, u, true))
            {
                return Err(Error::Invalid);
            }
        }
    }
    Ok(())
}
pub fn channel(v: &str) -> Channel {
    let s = v.to_ascii_lowercase();
    if s.contains("alpha") {
        Channel::Alpha
    } else if s.contains("beta") {
        Channel::Beta
    } else if s.contains("rc") {
        Channel::Rc
    } else if s.contains("preview") || s.contains("pre") {
        Channel::Preview
    } else if s.contains("dev") || s.contains("nightly") {
        Channel::Dev
    } else {
        Channel::Stable
    }
}
pub fn is_stable(c: Channel) -> bool {
    matches!(c, Channel::Stable | Channel::Lts)
}
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    fn nums(s: &str) -> Vec<u64> {
        s.split(|c: char| !c.is_ascii_digit())
            .filter_map(|x| x.parse().ok())
            .take(8)
            .collect()
    }
    let clean = |s: &str| {
        s.trim_start_matches("go")
            .trim_start_matches('v')
            .to_owned()
    };
    match (
        semver::Version::parse(&clean(a)),
        semver::Version::parse(&clean(b)),
    ) {
        (Ok(a), Ok(b)) => a.cmp(&b),
        _ => nums(a).cmp(&nums(b)).then_with(|| a.cmp(b)),
    }
}
pub fn latest(s: &Snapshot, lts: bool) -> Option<&Release> {
    s.releases
        .iter()
        .filter(|r| {
            if lts {
                r.channel == Channel::Lts
            } else {
                is_stable(r.channel)
            }
        })
        .max_by(|a, b| registry::compare(s.provider, &a.version, &b.version))
}
pub(crate) fn metadata_request(client: &Client, url: &str) -> reqwest::blocking::RequestBuilder {
    let request = client.get(url);
    if url.starts_with("https://registry.npmjs.org/") {
        request.header("Accept", "application/vnd.npm.install-v1+json")
    } else {
        request
    }
}
pub struct Http {
    client: Client,
    feeds: Option<http_cache::FeedStore>,
}
impl Http {
    pub fn new() -> Result<Self> {
        Ok(Self {
            feeds: None,
            client: Client::builder()
                .user_agent("DevUnison/0.3 catalog")
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(20))
                .connect_timeout(Duration::from_secs(8))
                .build()
                .map_err(|_| Error::Network)?,
        })
    }
    pub fn with_cache(path: &Path) -> Result<Self> {
        let mut http = Self::new()?;
        http.feeds = Some(http_cache::FeedStore::open(path)?);
        Ok(http)
    }
    pub fn text(&self, p: Provider, url: &str) -> Result<String> {
        if !allowed(p, url, false) {
            return Err(Error::Invalid);
        }
        if let Some(feeds) = &self.feeds {
            return feeds.fetch(&self.client, p, url);
        }
        let response = metadata_request(&self.client, url)
            .send()
            .map_err(|_| Error::Network)?;
        if response.status().as_u16() == 429
            || (response.status().as_u16() == 403
                && response
                    .headers()
                    .get("x-ratelimit-remaining")
                    .and_then(|v| v.to_str().ok())
                    == Some("0"))
        {
            return Err(Error::RateLimited);
        }
        if !response.status().is_success() {
            return Err(Error::Network);
        }
        if response
            .content_length()
            .is_some_and(|n| n > MAX_BODY as u64)
        {
            return Err(Error::Invalid);
        }
        let mut bytes = Vec::new();
        response
            .take(MAX_BODY as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Network)?;
        if bytes.len() > MAX_BODY {
            return Err(Error::Invalid);
        }
        String::from_utf8(bytes).map_err(|_| Error::Invalid)
    }

    /// Explicit header-only query for an allowlisted release asset. No payload downloaded.
    pub fn asset_size(&self, p: Provider, asset: &Asset) -> Result<Option<u64>> {
        if !allowed(p, &asset.url, true) {
            return Err(Error::Invalid);
        }
        if asset.size.is_some() {
            return Ok(asset.size);
        }
        let r = self
            .client
            .head(&asset.url)
            .send()
            .map_err(|_| Error::Network)?;
        if r.status().as_u16() == 429 {
            return Err(Error::RateLimited);
        }
        if !r.status().is_success() {
            return Err(Error::Network);
        }
        Ok(r.headers()
            .get(reqwest::header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|n| *n > 0))
    }

    pub fn json(&self, p: Provider, url: &str) -> Result<Value> {
        serde_json::from_str(&self.text(p, url)?).map_err(|_| Error::Invalid)
    }
}
pub trait Discovery {
    fn discover(&self, p: Provider) -> Result<Vec<Release>>;
}
impl Discovery for Http {
    fn discover(&self, p: Provider) -> Result<Vec<Release>> {
        if let Some(feeds) = &self.feeds {
            feeds.clear();
        }
        let releases = providers::discover(self, p)?;
        if let Some(feeds) = &self.feeds {
            let snapshot = Snapshot {
                schema_version: 1,
                provider: p,
                source: p.source().into(),
                fetched_at: now(),
                releases: releases.clone(),
            };
            validate_snapshot(&snapshot)?;
            if serde_json::to_vec(&snapshot)
                .map_err(|_| Error::Invalid)?
                .len()
                > MAX_BODY
            {
                return Err(Error::Invalid);
            }
            feeds.commit(p)?;
        }
        Ok(releases)
    }
}
pub struct Cache {
    db: Connection,
}
impl Cache {
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open(path).map_err(|_| Error::Cache)?;
        db.busy_timeout(Duration::from_secs(3))
            .map_err(|_| Error::Cache)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS provider_cache (provider TEXT PRIMARY KEY, snapshot TEXT, retry_at INTEGER NOT NULL DEFAULT 0); CREATE TABLE IF NOT EXISTS source_retry (host TEXT PRIMARY KEY,retry_at INTEGER NOT NULL);").map_err(|_|Error::Cache)?;
        Ok(Self { db })
    }
    fn get(&self, p: Provider) -> Result<(Option<Snapshot>, u64)> {
        let mut stmt = self
            .db
            .prepare("SELECT snapshot,retry_at FROM provider_cache WHERE provider=?1")
            .map_err(|_| Error::Cache)?;
        let mut rows = stmt.query([p.id()]).map_err(|_| Error::Cache)?;
        if let Some(r) = rows.next().map_err(|_| Error::Cache)? {
            let raw: Option<String> = r.get(0).map_err(|_| Error::Cache)?;
            let retry: i64 = r.get(1).map_err(|_| Error::Cache)?;
            let retry = u64::try_from(retry).map_err(|_| Error::Cache)?;
            let snap = raw
                .filter(|r| r.len() <= MAX_BODY)
                .and_then(|r| serde_json::from_str::<Snapshot>(&r).ok())
                .filter(|s| s.provider == p && validate_snapshot(s).is_ok());
            Ok((snap, retry))
        } else {
            Ok((None, 0))
        }
    }
    pub fn read(&self, p: Provider, t: u64) -> Result<View> {
        let (snapshot, retry) = self.get(p)?;
        let status = if retry > t {
            if snapshot.is_some() {
                "stale"
            } else {
                "unavailable"
            }
        } else if snapshot
            .as_ref()
            .is_some_and(|s| s.fetched_at <= t && t - s.fetched_at < TTL)
        {
            "fresh"
        } else if snapshot.is_some() {
            "stale"
        } else {
            "empty"
        };
        Ok(View {
            provider: p,
            status: status.into(),
            error: None,
            snapshot,
            retry_at: (retry > t).then_some(retry),
        })
    }
    pub fn refresh(
        &mut self,
        p: Provider,
        t: u64,
        force: bool,
        source: &impl Discovery,
    ) -> Result<View> {
        let prior = self.read(p, t)?;
        if prior.retry_at.is_some()
            || (!force && prior.status == "fresh")
            || prior
                .snapshot
                .as_ref()
                .is_some_and(|s| s.fetched_at <= t && t - s.fetched_at < 60)
        {
            return Ok(prior);
        }
        // Share the primary-host throttle across providers, while preserving existing fresh snapshots.
        let host = Url::parse(p.source())
            .map_err(|_| Error::Invalid)?
            .host_str()
            .ok_or(Error::Invalid)?
            .to_owned();
        let host_retry = self.db.query_row(
            "SELECT retry_at FROM source_retry WHERE host=?1",
            [&host],
            |r| r.get::<_, i64>(0),
        );
        let host_retry = match host_retry {
            Ok(n) => u64::try_from(n).map_err(|_| Error::Cache)?,
            Err(rusqlite::Error::QueryReturnedNoRows) => 0,
            Err(_) => return Err(Error::Cache),
        };
        if host_retry > t {
            return Ok(View {
                provider: p,
                status: if prior.snapshot.is_some() {
                    "stale"
                } else {
                    "unavailable"
                }
                .into(),
                error: Some("Source rate limited; shared cooldown active".into()),
                snapshot: prior.snapshot,
                retry_at: Some(host_retry),
            });
        }
        let result = source.discover(p).and_then(|releases| {
            let s = Snapshot {
                schema_version: 1,
                provider: p,
                source: p.source().into(),
                fetched_at: t,
                releases,
            };
            validate_snapshot(&s)?;
            Ok(s)
        });
        match result {
            Ok(s) => {
                let raw = serde_json::to_string(&s).map_err(|_| Error::Invalid)?;
                if raw.len() > MAX_BODY {
                    return Err(Error::Invalid);
                }
                self.db.execute("INSERT INTO provider_cache(provider,snapshot,retry_at) VALUES (?1,?2,0) ON CONFLICT(provider) DO UPDATE SET snapshot=excluded.snapshot,retry_at=0",params![p.id(),raw]).map_err(|_|Error::Cache)?;
                self.read(p, t)
            }
            Err(e) => {
                let retry = t.saturating_add(if matches!(e, Error::RateLimited) {
                    3600
                } else {
                    RETRY
                });
                if matches!(e, Error::RateLimited) {
                    self.db.execute("INSERT INTO source_retry(host,retry_at) VALUES (?1,?2) ON CONFLICT(host) DO UPDATE SET retry_at=max(retry_at,excluded.retry_at)",params![host,i64::try_from(retry).map_err(|_|Error::Cache)?]).map_err(|_|Error::Cache)?;
                }
                self.db.execute("INSERT INTO provider_cache(provider,retry_at) VALUES (?1,?2) ON CONFLICT(provider) DO UPDATE SET retry_at=excluded.retry_at",params![p.id(),i64::try_from(retry).map_err(|_|Error::Cache)?]).map_err(|_|Error::Cache)?;
                Ok(View {
                    provider: p,
                    status: if prior.snapshot.is_some() {
                        "stale"
                    } else {
                        "unavailable"
                    }
                    .into(),
                    error: Some(e.to_string()),
                    snapshot: prior.snapshot,
                    retry_at: Some(retry),
                })
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::Cell;
    fn release(v: &str, c: Channel) -> Release {
        Release {
            version: v.into(),
            channel: c,
            date: None,
            eol: None,
            notes: None,
            requirements: Default::default(),
            assets: vec![],
        }
    }
    fn snap(p: Provider, rs: Vec<Release>) -> Snapshot {
        Snapshot {
            schema_version: 1,
            provider: p,
            source: p.source().into(),
            fetched_at: 100,
            releases: rs,
        }
    }
    fn cache() -> Cache {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE provider_cache(provider TEXT PRIMARY KEY,snapshot TEXT,retry_at INTEGER NOT NULL DEFAULT 0); CREATE TABLE source_retry(host TEXT PRIMARY KEY,retry_at INTEGER NOT NULL)").unwrap();
        Cache { db }
    }
    struct Fake {
        calls: Cell<usize>,
        fail: bool,
        rate: bool,
    }
    impl Discovery for Fake {
        fn discover(&self, _: Provider) -> Result<Vec<Release>> {
            self.calls.set(self.calls.get() + 1);
            if self.rate {
                Err(Error::RateLimited)
            } else if self.fail {
                Err(Error::Network)
            } else {
                Ok(vec![release("v20.1.0", Channel::Stable)])
            }
        }
    }
    #[test]
    fn seed_is_valid() {
        let c = catalog().unwrap();
        assert!(c.entries.len() > 140);
        assert_eq!(
            c.entries.iter().filter(|e| e.kind == "language").count(),
            20
        );
        assert_eq!(
            c.entries.iter().filter(|e| e.provider.is_some()).count(),
            Provider::ALL.len()
        );
    }
    #[test]
    fn malformed_and_executable_fields_denied() {
        let raw = include_str!("../../../catalog/catalog-v1.json");
        let mut v: Value = serde_json::from_str(raw).unwrap();
        v["entries"][0]["command"] = json!("shell");
        assert!(parse_catalog(&v.to_string()).is_err());
        let mut v: Value = serde_json::from_str(raw).unwrap();
        v["schema_version"] = json!(2);
        assert!(parse_catalog(&v.to_string()).is_err());
    }
    #[test]
    fn bad_reference_and_duplicate() {
        let mut v: Value =
            serde_json::from_str(include_str!("../../../catalog/catalog-v1.json")).unwrap();
        v["entries"][0]["requires"] = json!(["missing"]);
        assert!(parse_catalog(&v.to_string()).is_err());
        v["entries"][0]["requires"] = json!([]);
        v["entries"][1]["id"] = v["entries"][0]["id"].clone();
        assert!(parse_catalog(&v.to_string()).is_err());
    }
    #[test]
    fn signature_and_tamper() {
        use ed25519_dalek::{Signer, SigningKey};
        let key = SigningKey::from_bytes(&[7; 32]);
        let raw = include_bytes!("../../../catalog/catalog-v1.json");
        let sig = key.sign(raw).to_bytes();
        assert!(verify_signed_catalog(raw, &sig, &key.verifying_key().to_bytes()).is_ok());
        let mut changed = raw.to_vec();
        changed.push(b' ');
        assert!(verify_signed_catalog(&changed, &sig, &key.verifying_key().to_bytes()).is_err());
        let wrong = SigningKey::from_bytes(&[8; 32]);
        assert!(verify_signed_catalog(raw, &sig, &wrong.verifying_key().to_bytes()).is_err());
    }
    #[test]
    fn url_policy() {
        assert!(allowed(
            Provider::Node,
            "https://nodejs.org/dist/index.json",
            false
        ));
        for u in [
            "http://nodejs.org/dist/index.json",
            "https://nodejs.org.evil.test/dist/index.json",
            "https://nodejs.org@evil.test/dist/index.json",
            "https://nodejs.org:444/dist/index.json",
            "https://nodejs.org/dist/../private",
            "https://127.0.0.1/dist/index.json",
        ] {
            assert!(!allowed(Provider::Node, u, false), "{u}");
        }
    }
    #[test]
    fn version_channels_and_order() {
        let s = snap(
            Provider::Node,
            vec![
                release("v30.0.0-alpha.1", Channel::Alpha),
                release("v20.10.0", Channel::Lts),
                release("v20.9.0", Channel::Lts),
                release("v22.1.0", Channel::Stable),
            ],
        );
        assert_eq!(latest(&s, false).unwrap().version, "v22.1.0");
        assert_eq!(latest(&s, true).unwrap().version, "v20.10.0");
        assert_eq!(channel("go1.28rc1"), Channel::Rc);
    }
    #[test]
    fn invalid_asset_checksum() {
        let mut s = snap(Provider::Node, vec![release("v20.0.0", Channel::Stable)]);
        s.releases[0].assets.push(Asset {
            os: "windows".into(),
            arch: "x64".into(),
            url: "https://nodejs.org/dist/v20.0.0/node.zip".into(),
            size: None,
            checksum: Some("bad".into()),
            checksum_url: None,
            signature_url: None,
        });
        assert!(validate_snapshot(&s).is_err());
    }
    #[test]
    fn fresh_cache_and_force_cooldown() {
        let mut c = cache();
        let f = Fake {
            calls: Cell::new(0),
            fail: false,
            rate: false,
        };
        assert_eq!(
            c.refresh(Provider::Node, 100, false, &f).unwrap().status,
            "fresh"
        );
        c.refresh(Provider::Node, 101, true, &f).unwrap();
        c.refresh(Provider::Node, 200, false, &f).unwrap();
        assert_eq!(f.calls.get(), 1);
        c.refresh(Provider::Node, 200, true, &f).unwrap();
        assert_eq!(f.calls.get(), 2);
    }
    #[test]
    fn failure_preserves_last_good_and_backoff() {
        let mut c = cache();
        let f = Fake {
            calls: Cell::new(0),
            fail: false,
            rate: false,
        };
        c.refresh(Provider::Node, 100, false, &f).unwrap();
        let bad = Fake {
            calls: Cell::new(0),
            fail: true,
            rate: false,
        };
        let r = c.refresh(Provider::Node, 100 + TTL, false, &bad).unwrap();
        assert_eq!(r.status, "stale");
        assert_eq!(r.snapshot.unwrap().fetched_at, 100);
        c.refresh(Provider::Node, 101 + TTL, true, &bad).unwrap();
        assert_eq!(bad.calls.get(), 1);
    }
    #[test]
    fn rate_limit_no_cache() {
        let mut c = cache();
        let f = Fake {
            calls: Cell::new(0),
            fail: false,
            rate: true,
        };
        let v = c.refresh(Provider::Go, 100, true, &f).unwrap();
        assert_eq!(v.retry_at, Some(3700));
        assert_eq!(v.status, "unavailable");
        c.refresh(Provider::Go, 200, true, &f).unwrap();
        assert_eq!(f.calls.get(), 1);
    }
    #[test]
    fn corrupt_cache_rejected() {
        let c = cache();
        c.db.execute("INSERT INTO provider_cache VALUES ('node','{}',0)", [])
            .unwrap();
        assert!(c.read(Provider::Node, 100).unwrap().snapshot.is_none());
    }
    #[test]
    fn node_fixture() {
        let v = json!([{"version":"v30.0.0-alpha.1","date":"2026-01-01","lts":false,"files":["win-x64-zip"]},{"version":"v20.1.0","date":"2025-01-01","lts":"test","files":["win-arm64-zip","osx-x64-tar"]}]);
        let rs = providers::node(&v, &json!({"v20":{"end":"2027-01-01"}})).unwrap();
        let s = snap(Provider::Node, rs);
        validate_snapshot(&s).unwrap();
        assert_eq!(latest(&s, true).unwrap().eol.as_deref(), Some("2027-01-01"));
        assert_eq!(s.releases[0].channel, Channel::Alpha);
    }
    #[test]
    fn go_fixture() {
        let v = json!([{"version":"go1.23.1","stable":true,"files":[{"kind":"archive","os":"windows","arch":"amd64","filename":"go1.23.1.windows-amd64.zip","sha256":"a".repeat(64),"size":42}]}]);
        let s = snap(Provider::Go, providers::go(&v).unwrap());
        validate_snapshot(&s).unwrap();
        assert_eq!(s.releases[0].assets[0].size, Some(42));
    }
    #[test]
    fn flutter_malicious_path() {
        let v = json!({"base_url":"https://storage.googleapis.com/flutter_infra_release/releases","releases":[{"version":"3.0.0","channel":"stable","archive":"stable/windows/../bad.zip"}]});
        assert!(providers::flutter(&v, "windows").is_err());
    }
    #[test]
    fn composer_fixture() {
        let v = json!({"stable":[{"version":"2.2.0","path":"/download/2.2.0/composer.phar","lts":true}]});
        let s = snap(Provider::Composer, providers::composer(&v).unwrap());
        validate_snapshot(&s).unwrap();
        assert_eq!(s.releases[0].channel, Channel::Lts);
    }
    #[test]
    fn dotnet_fixture() {
        let v = json!({"release-type":"lts","eol-date":"2028-01-01","releases":[{"release-date":"2026-01-01","sdk":{"version":"10.0.100","files":[{"rid":"win-x64","url":"https://builds.dotnet.microsoft.com/dotnet/Sdk/10.0.100/sdk.zip","hash":"a".repeat(128)}]}}]});
        let s = snap(Provider::Dotnet, providers::dotnet(&v).unwrap());
        validate_snapshot(&s).unwrap();
        assert_eq!(s.releases[0].assets[0].arch, "x64");
    }
    #[test]
    fn jdk_fixture() {
        let v = json!([{"version":{"semver":"21.0.1+9"},"binary":{"os":"windows","architecture":"x64","package":{"link":"https://github.com/adoptium/temurin21-binaries/releases/download/test/a.zip","checksum":"a".repeat(64)}}}]);
        let s = snap(Provider::Jdk, providers::jdk(&v, true).unwrap());
        validate_snapshot(&s).unwrap();
    }
    #[test]
    fn python_fixture() {
        let v = json!([{"name":"Python 3.15.0rc1","is_published":true,"pre_release":true},{"name":"Python 3.14.2","is_published":true,"pre_release":false},{"name":"Python install manager 1","is_published":true,"pre_release":false}]);
        let s = snap(Provider::Python, providers::python(&v).unwrap());
        assert_eq!(s.releases.len(), 2);
        assert_eq!(latest(&s, false).unwrap().version, "3.14.2");
    }
    #[test]
    fn php_fixture() {
        let v = json!({"8":{"version":"8.6.0","date":"1 Dec 2026"}});
        let s = snap(Provider::Php, providers::php(&v).unwrap());
        validate_snapshot(&s).unwrap();
    }
    #[test]
    fn rust_fixture() {
        let v="[pkg.rust]\nversion = '1.90.0 (test)'\n[pkg.rust.target.x86_64-pc-windows-msvc]\navailable = true\nxz_url = 'https://static.rust-lang.org/dist/rust.tar.xz'\n";
        let s = snap(Provider::Rust, providers::rust(v, Channel::Stable).unwrap());
        validate_snapshot(&s).unwrap();
    }
    #[test]
    fn legacy_go_without_digest_and_flutter_hotfix() {
        let g = json!([{"version":"go1.6beta1","stable":false,"files":[{"kind":"archive","os":"windows","arch":"amd64","filename":"go1.6beta1.windows-amd64.zip","sha256":"","size":42}]}]);
        let s = snap(Provider::Go, providers::go(&g).unwrap());
        validate_snapshot(&s).unwrap();
        assert!(s.releases[0].assets[0].checksum.is_none());
        let f = json!({"base_url":"https://storage.googleapis.com/flutter_infra_release/releases","releases":[{"version":"v1.12.13+hotfix.9","channel":"stable","archive":"stable/windows/flutter_windows_v1.12.13+hotfix.9-stable.zip"}]});
        validate_snapshot(&snap(
            Provider::Flutter,
            providers::flutter(&f, "windows").unwrap(),
        ))
        .unwrap();
    }
    #[test]
    fn dotnet_unknown_rid_is_not_assigned_an_architecture() {
        let v = json!({"releases":[{"sdk":{"version":"3.1.100","files":[{"rid":"","url":"https://download.microsoft.com/download/legacy.exe"},{"rid":"win-x64","url":"https://download.microsoft.com/download/legacy-x64.exe","hash":"a".repeat(128)}]}}]});
        let s = snap(Provider::Dotnet, providers::dotnet(&v).unwrap());
        validate_snapshot(&s).unwrap();
        assert_eq!(s.releases[0].assets.len(), 1);
    }
    #[test]
    fn malformed_rust_feed_never_panics() {
        for raw in ["", "[pkg]", "[pkg.rust]", "not toml"] {
            assert!(providers::rust(raw, Channel::Stable).is_err());
        }
    }
    #[test]
    fn disk_cache_reopen_and_offline() {
        let dir = std::env::temp_dir().join(format!(
            "devunison-catalog-test-{}-{}",
            std::process::id(),
            now()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("cache.sqlite3");
        let f = Fake {
            calls: Cell::new(0),
            fail: false,
            rate: false,
        };
        {
            let mut c = Cache::open(&path).unwrap();
            c.refresh(Provider::Node, 100, false, &f).unwrap();
        }
        {
            let c = Cache::open(&path).unwrap();
            let v = c.read(Provider::Node, 100 + TTL).unwrap();
            assert_eq!(v.status, "stale");
            assert_eq!(v.snapshot.unwrap().releases[0].version, "v20.1.0");
        }
        assert_eq!(f.calls.get(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn shared_source_rate_limit_stops_other_provider_requests() {
        let mut c = cache();
        let f = Fake {
            calls: Cell::new(0),
            fail: false,
            rate: true,
        };
        assert_eq!(
            c.refresh(Provider::MetaReact, 100, true, &f)
                .unwrap()
                .status,
            "unavailable"
        );
        let v = c.refresh(Provider::MetaVue, 101, true, &f).unwrap();
        assert_eq!(v.status, "unavailable");
        assert_eq!(f.calls.get(), 1);
        assert_eq!(v.retry_at, Some(3700));
    }
    #[test]
    fn asset_size_does_not_accept_arbitrary_url() {
        let a = Asset {
            os: "windows".into(),
            arch: "x64".into(),
            url: "https://example.com/unknown.zip".into(),
            size: None,
            checksum: None,
            checksum_url: None,
            signature_url: None,
        };
        assert!(matches!(
            Http::new().unwrap().asset_size(Provider::Flutter, &a),
            Err(Error::Invalid)
        ));
    }
}
