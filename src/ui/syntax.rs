use std::path::Path;

/// Basic syntax highlighter for common file types
pub struct SyntaxHighlighter;

impl SyntaxHighlighter {
    /// Get file type based on filename first, then extension.
    pub fn get_file_type(path: &Path) -> FileType {
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let file_name_lower = file_name.to_ascii_lowercase();

        if let Some(file_type) = FileType::from_file_name(&file_name_lower) {
            return file_type;
        }

        path.extension()
            .and_then(|ext| ext.to_str())
            .and_then(FileType::from_extension)
            .unwrap_or(FileType::Unknown)
    }

    /// Apply basic syntax highlighting to text
    pub fn highlight(content: &str, file_type: FileType) -> String {
        match file_type {
            FileType::Rust => Self::highlight_rust(content),
            FileType::Toml => Self::highlight_toml(content),
            FileType::Json => Self::highlight_json(content),
            FileType::Markdown => Self::highlight_markdown(content),
            _ => content.to_string(),
        }
    }

    fn highlight_rust(content: &str) -> String {
        let keywords = [
            "fn", "let", "mut", "const", "static", "struct", "enum", "impl", "trait", "pub", "use",
            "mod", "crate", "self", "super", "if", "else", "match", "for", "while", "loop",
            "return", "break", "continue", "async", "await",
        ];

        let mut result = content.to_string();
        for keyword in &keywords {
            result = result.replace(&format!(" {} ", keyword), &format!(" {} ", keyword));
        }
        result
    }

    fn highlight_toml(content: &str) -> String {
        content.to_string()
    }

    fn highlight_json(content: &str) -> String {
        content.to_string()
    }

    fn highlight_markdown(content: &str) -> String {
        content.to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    Rust,
    Toml,
    Json,
    Markdown,
    Text,
    JavaScript,
    TypeScript,
    Python,
    Html,
    Css,
    Xml,
    Yaml,
    Shell,
    PowerShell,
    Batch,
    C,
    Cpp,
    CSharp,
    Go,
    Java,
    Kotlin,
    Swift,
    Php,
    Ruby,
    Scala,
    Lua,
    Dart,
    R,
    Perl,
    Elixir,
    Erlang,
    Zig,
    Nim,
    Nix,
    Bazel,
    Meson,
    Ocaml,
    Haskell,
    Clojure,
    Julia,
    Sql,
    Docker,
    Makefile,
    CMake,
    Terraform,
    Hcl,
    Nginx,
    Gradle,
    Maven,
    NuGet,
    Razor,
    Latex,
    Config,
    Git,
    Env,
    Lock,
    Proto,
    GraphQl,
    OpenApi,
    Vue,
    Svelte,
    Astro,
    Helm,
    Kubernetes,
    Ansible,
    Notebook,
    Csv,
    Tsv,
    Spreadsheet,
    Document,
    Presentation,
    Parquet,
    Feather,
    Image,
    Svg,
    Pdf,
    Archive,
    Unknown,
}

impl FileType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Rust => "RS",
            Self::Toml => "TOML",
            Self::Json => "JSON",
            Self::Markdown => "MD",
            Self::Text => "TXT",
            Self::JavaScript => "JS",
            Self::TypeScript => "TS",
            Self::Python => "PY",
            Self::Html => "HTML",
            Self::Css => "CSS",
            Self::Xml => "XML",
            Self::Yaml => "YAML",
            Self::Shell => "SH",
            Self::PowerShell => "PS",
            Self::Batch => "BAT",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::CSharp => "C#",
            Self::Go => "GO",
            Self::Java => "JAVA",
            Self::Kotlin => "KT",
            Self::Swift => "SW",
            Self::Php => "PHP",
            Self::Ruby => "RB",
            Self::Scala => "SC",
            Self::Lua => "LUA",
            Self::Dart => "DART",
            Self::R => "R",
            Self::Perl => "PL",
            Self::Elixir => "EX",
            Self::Erlang => "ERL",
            Self::Zig => "ZIG",
            Self::Nim => "NIM",
            Self::Nix => "NIX",
            Self::Bazel => "BZL",
            Self::Meson => "MES",
            Self::Ocaml => "ML",
            Self::Haskell => "HS",
            Self::Clojure => "CLJ",
            Self::Julia => "JL",
            Self::Sql => "SQL",
            Self::Docker => "DOCK",
            Self::Makefile => "MAKE",
            Self::CMake => "CMK",
            Self::Terraform => "TF",
            Self::Hcl => "HCL",
            Self::Nginx => "NGX",
            Self::Gradle => "GRDL",
            Self::Maven => "MVN",
            Self::NuGet => "NUG",
            Self::Razor => "CSHT",
            Self::Latex => "TEX",
            Self::Config => "CFG",
            Self::Git => "GIT",
            Self::Env => "ENV",
            Self::Lock => "LOCK",
            Self::Proto => "PB",
            Self::GraphQl => "GQL",
            Self::OpenApi => "API",
            Self::Vue => "VUE",
            Self::Svelte => "SVEL",
            Self::Astro => "ASTR",
            Self::Helm => "HELM",
            Self::Kubernetes => "K8S",
            Self::Ansible => "ANS",
            Self::Notebook => "NB",
            Self::Csv => "CSV",
            Self::Tsv => "TSV",
            Self::Spreadsheet => "XLS",
            Self::Document => "DOC",
            Self::Presentation => "PPT",
            Self::Parquet => "PQT",
            Self::Feather => "FTH",
            Self::Image => "IMG",
            Self::Svg => "SVG",
            Self::Pdf => "PDF",
            Self::Archive => "ZIP",
            Self::Unknown => "FILE",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Toml => "TOML",
            Self::Json => "JSON",
            Self::Markdown => "Markdown",
            Self::Text => "Text",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::Python => "Python",
            Self::Html => "HTML",
            Self::Css => "CSS",
            Self::Xml => "XML",
            Self::Yaml => "YAML",
            Self::Shell => "Shell",
            Self::PowerShell => "PowerShell",
            Self::Batch => "Batch",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::CSharp => "C#",
            Self::Go => "Go",
            Self::Java => "Java",
            Self::Kotlin => "Kotlin",
            Self::Swift => "Swift",
            Self::Php => "PHP",
            Self::Ruby => "Ruby",
            Self::Scala => "Scala",
            Self::Lua => "Lua",
            Self::Dart => "Dart",
            Self::R => "R",
            Self::Perl => "Perl",
            Self::Elixir => "Elixir",
            Self::Erlang => "Erlang",
            Self::Zig => "Zig",
            Self::Nim => "Nim",
            Self::Nix => "Nix",
            Self::Bazel => "Bazel",
            Self::Meson => "Meson",
            Self::Ocaml => "OCaml",
            Self::Haskell => "Haskell",
            Self::Clojure => "Clojure",
            Self::Julia => "Julia",
            Self::Sql => "SQL",
            Self::Docker => "Docker",
            Self::Makefile => "Makefile",
            Self::CMake => "CMake",
            Self::Terraform => "Terraform",
            Self::Hcl => "HCL",
            Self::Nginx => "Nginx",
            Self::Gradle => "Gradle",
            Self::Maven => "Maven",
            Self::NuGet => "NuGet",
            Self::Razor => "Razor",
            Self::Latex => "LaTeX",
            Self::Config => "Config",
            Self::Git => "Git",
            Self::Env => "Environment",
            Self::Lock => "Lockfile",
            Self::Proto => "Protocol Buffers",
            Self::GraphQl => "GraphQL",
            Self::OpenApi => "OpenAPI",
            Self::Vue => "Vue",
            Self::Svelte => "Svelte",
            Self::Astro => "Astro",
            Self::Helm => "Helm",
            Self::Kubernetes => "Kubernetes",
            Self::Ansible => "Ansible",
            Self::Notebook => "Notebook",
            Self::Csv => "CSV",
            Self::Tsv => "TSV",
            Self::Spreadsheet => "Spreadsheet",
            Self::Document => "Document",
            Self::Presentation => "Presentation",
            Self::Parquet => "Parquet",
            Self::Feather => "Feather",
            Self::Image => "Image",
            Self::Svg => "SVG",
            Self::Pdf => "PDF",
            Self::Archive => "Archive",
            Self::Unknown => "File",
        }
    }

    fn from_file_name(file_name_lower: &str) -> Option<Self> {
        match file_name_lower {
            "dockerfile" | "containerfile" | "docker-compose.yml" | "docker-compose.yaml" => {
                Some(Self::Docker)
            }
            "makefile" | "gnumakefile" | "makefile.am" | "makefile.in" | "justfile" => {
                Some(Self::Makefile)
            }
            "cmakelists.txt" => Some(Self::CMake),
            "nginx.conf" => Some(Self::Nginx),
            "flake.nix" | "shell.nix" | "default.nix" => Some(Self::Nix),
            "workspace" | "workspace.bazel" | "build" | "build.bazel" | "module.bazel" => {
                Some(Self::Bazel)
            }
            "meson.build" | "meson.options" => Some(Self::Meson),
            "build.gradle"
            | "settings.gradle"
            | "gradle.properties"
            | "build.gradle.kts"
            | "settings.gradle.kts" => Some(Self::Gradle),
            "pom.xml" | "mvnw" | "mvnw.cmd" => Some(Self::Maven),
            "nuget.config" | "packages.config" => Some(Self::NuGet),
            ".gitignore" | ".gitattributes" | ".gitmodules" => Some(Self::Git),
            ".env" | ".env.local" | ".env.development" | ".env.production" | ".env.test"
            | ".env.example" => Some(Self::Env),
            "cargo.lock"
            | "package-lock.json"
            | "composer.lock"
            | "gemfile.lock"
            | "podfile.lock"
            | "bun.lockb"
            | "bun.lock"
            | "yarn.lock"
            | "pnpm-lock.yaml"
            | "mix.lock"
            | ".terraform.lock.hcl"
            | "pipfile.lock" => Some(Self::Lock),
            "package.json" | "tsconfig.json" | "jsconfig.json" | "biome.json" | "deno.json"
            | "deno.jsonc" => Some(Self::Json),
            "cargo.toml" | "rustfmt.toml" | "clippy.toml" => Some(Self::Toml),
            "project.clj" => Some(Self::Clojure),
            "mix.exs" => Some(Self::Elixir),
            "rebar.config" => Some(Self::Erlang),
            "build.zig.zon" => Some(Self::Zig),
            "chart.yaml" | "chart.lock" | ".helmignore" | "values.yaml" | "values.yml" => {
                Some(Self::Helm)
            }
            "kustomization.yaml" | "kustomization.yml" | "kubeconfig" => Some(Self::Kubernetes),
            "openapi.yaml" | "openapi.yml" | "openapi.json" | "swagger.yaml" | "swagger.yml"
            | "swagger.json" => Some(Self::OpenApi),
            "playbook.yml" | "playbook.yaml" | "ansible.cfg" => Some(Self::Ansible),
            "requirements.txt" | "pipfile" => Some(Self::Config),
            "readme" | "readme.md" | "changelog.md" | "contributing.md" => Some(Self::Markdown),
            _ if file_name_lower.starts_with(".env.") => Some(Self::Env),
            _ if file_name_lower.ends_with(".cshtml") || file_name_lower.ends_with(".razor") => {
                Some(Self::Razor)
            }
            _ if file_name_lower.ends_with("-deployment.yaml")
                || file_name_lower.ends_with("-deployment.yml")
                || file_name_lower.ends_with("-service.yaml")
                || file_name_lower.ends_with("-service.yml")
                || file_name_lower.ends_with("-ingress.yaml")
                || file_name_lower.ends_with("-ingress.yml")
                || file_name_lower.ends_with("-statefulset.yaml")
                || file_name_lower.ends_with("-statefulset.yml")
                || file_name_lower.ends_with("-daemonset.yaml")
                || file_name_lower.ends_with("-daemonset.yml")
                || file_name_lower.ends_with("-configmap.yaml")
                || file_name_lower.ends_with("-configmap.yml") =>
            {
                Some(Self::Kubernetes)
            }
            _ => None,
        }
    }

    fn from_extension(extension: &str) -> Option<Self> {
        match extension.to_ascii_lowercase().as_str() {
            "rs" => Some(Self::Rust),
            "toml" => Some(Self::Toml),
            "json" | "jsonc" => Some(Self::Json),
            "md" | "mdx" | "rst" => Some(Self::Markdown),
            "txt" | "log" => Some(Self::Text),
            "js" | "mjs" | "cjs" | "jsx" => Some(Self::JavaScript),
            "ts" | "mts" | "cts" | "tsx" => Some(Self::TypeScript),
            "py" | "pyi" | "pyw" => Some(Self::Python),
            "html" | "htm" => Some(Self::Html),
            "css" | "scss" | "sass" | "less" => Some(Self::Css),
            "xml" | "xsd" | "xsl" | "xslt" => Some(Self::Xml),
            "yaml" | "yml" => Some(Self::Yaml),
            "sh" | "bash" | "zsh" | "fish" => Some(Self::Shell),
            "ps1" | "psm1" | "psd1" => Some(Self::PowerShell),
            "bat" | "cmd" => Some(Self::Batch),
            "c" | "h" => Some(Self::C),
            "cc" | "cp" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => Some(Self::Cpp),
            "cs" => Some(Self::CSharp),
            "go" => Some(Self::Go),
            "java" => Some(Self::Java),
            "kt" | "kts" => Some(Self::Kotlin),
            "swift" => Some(Self::Swift),
            "php" | "phtml" => Some(Self::Php),
            "rb" | "ru" | "rake" | "gemspec" => Some(Self::Ruby),
            "scala" | "sc" => Some(Self::Scala),
            "lua" => Some(Self::Lua),
            "dart" => Some(Self::Dart),
            "r" | "rmd" => Some(Self::R),
            "pl" | "pm" | "pod" => Some(Self::Perl),
            "ex" | "exs" | "heex" => Some(Self::Elixir),
            "erl" | "hrl" => Some(Self::Erlang),
            "zig" => Some(Self::Zig),
            "nim" | "nims" => Some(Self::Nim),
            "nix" => Some(Self::Nix),
            "bzl" => Some(Self::Bazel),
            "ml" | "mli" | "mll" | "mly" => Some(Self::Ocaml),
            "hs" | "lhs" => Some(Self::Haskell),
            "clj" | "cljs" | "cljc" | "edn" => Some(Self::Clojure),
            "jl" => Some(Self::Julia),
            "sql" => Some(Self::Sql),
            "tf" | "tfvars" => Some(Self::Terraform),
            "hcl" => Some(Self::Hcl),
            "gradle" => Some(Self::Gradle),
            "nuspec" | "csproj" | "fsproj" | "vbproj" => Some(Self::NuGet),
            "cshtml" | "razor" => Some(Self::Razor),
            "tex" | "sty" | "cls" | "bib" => Some(Self::Latex),
            "cmake" => Some(Self::CMake),
            "conf" | "config" | "cfg" | "ini" | "properties" | "editorconfig" => Some(Self::Config),
            "lock" => Some(Self::Lock),
            "proto" => Some(Self::Proto),
            "graphql" | "gql" => Some(Self::GraphQl),
            "openapi" => Some(Self::OpenApi),
            "vue" => Some(Self::Vue),
            "svelte" => Some(Self::Svelte),
            "astro" => Some(Self::Astro),
            "tpl" => Some(Self::Helm),
            "ipynb" => Some(Self::Notebook),
            "csv" => Some(Self::Csv),
            "tsv" | "tab" => Some(Self::Tsv),
            "xlsx" | "xls" | "ods" => Some(Self::Spreadsheet),
            "doc" | "docx" | "odt" => Some(Self::Document),
            "ppt" | "pptx" | "odp" => Some(Self::Presentation),
            "parquet" => Some(Self::Parquet),
            "feather" | "arrow" => Some(Self::Feather),
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "tif" | "tiff" | "avif" => {
                Some(Self::Image)
            }
            "svg" => Some(Self::Svg),
            "pdf" => Some(Self::Pdf),
            "zip" | "7z" | "rar" | "tar" | "gz" | "tgz" | "xz" | "bz2" => Some(Self::Archive),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FileType, SyntaxHighlighter};
    use std::path::Path;

    #[test]
    fn detects_special_files_by_name() {
        assert_eq!(
            SyntaxHighlighter::get_file_type(Path::new("Dockerfile")),
            FileType::Docker
        );
        assert_eq!(
            SyntaxHighlighter::get_file_type(Path::new("Makefile")),
            FileType::Makefile
        );
        assert_eq!(
            SyntaxHighlighter::get_file_type(Path::new("CMakeLists.txt")),
            FileType::CMake
        );
        assert_eq!(
            SyntaxHighlighter::get_file_type(Path::new(".gitignore")),
            FileType::Git
        );
        assert_eq!(
            SyntaxHighlighter::get_file_type(Path::new(".env.local")),
            FileType::Env
        );
        assert_eq!(
            SyntaxHighlighter::get_file_type(Path::new("Cargo.lock")),
            FileType::Lock
        );
        assert_eq!(
            SyntaxHighlighter::get_file_type(Path::new("package.json")),
            FileType::Json
        );
        assert_eq!(
            SyntaxHighlighter::get_file_type(Path::new("Cargo.toml")),
            FileType::Toml
        );
    }

    #[test]
    fn detects_mainstream_code_extensions() {
        let cases = [
            ("main.rs", FileType::Rust),
            ("index.tsx", FileType::TypeScript),
            ("app.jsx", FileType::JavaScript),
            ("server.py", FileType::Python),
            ("program.cs", FileType::CSharp),
            ("main.go", FileType::Go),
            ("App.java", FileType::Java),
            ("build.kts", FileType::Kotlin),
            ("View.swift", FileType::Swift),
            ("index.php", FileType::Php),
            ("app.rb", FileType::Ruby),
            ("service.scala", FileType::Scala),
            ("plugin.lua", FileType::Lua),
            ("main.dart", FileType::Dart),
            ("query.sql", FileType::Sql),
            ("schema.proto", FileType::Proto),
            ("query.graphql", FileType::GraphQl),
            ("component.vue", FileType::Vue),
            ("route.svelte", FileType::Svelte),
            ("page.astro", FileType::Astro),
        ];

        for (path, expected) in cases {
            assert_eq!(
                SyntaxHighlighter::get_file_type(Path::new(path)),
                expected,
                "{path}"
            );
        }
    }

    #[test]
    fn detects_frontend_config_and_assets() {
        let cases = [
            ("styles.scss", FileType::Css),
            ("layout.html", FileType::Html),
            ("config.yaml", FileType::Yaml),
            ("settings.xml", FileType::Xml),
            ("script.sh", FileType::Shell),
            ("profile.ps1", FileType::PowerShell),
            ("build.cmd", FileType::Batch),
            ("app.conf", FileType::Config),
            ("logo.svg", FileType::Svg),
            ("photo.png", FileType::Image),
            ("guide.pdf", FileType::Pdf),
            ("archive.tgz", FileType::Archive),
            ("notes.md", FileType::Markdown),
            ("latest.log", FileType::Text),
        ];

        for (path, expected) in cases {
            assert_eq!(
                SyntaxHighlighter::get_file_type(Path::new(path)),
                expected,
                "{path}"
            );
        }
    }

    #[test]
    fn detects_second_tier_languages_and_tools() {
        let cases = [
            ("analysis.R", FileType::R),
            ("script.pl", FileType::Perl),
            ("app.exs", FileType::Elixir),
            ("server.erl", FileType::Erlang),
            ("main.zig", FileType::Zig),
            ("tool.nim", FileType::Nim),
            ("lexer.mll", FileType::Ocaml),
            ("Main.hs", FileType::Haskell),
            ("core.cljc", FileType::Clojure),
            ("notebook.jl", FileType::Julia),
            ("infra.tf", FileType::Terraform),
            ("flake.hcl", FileType::Hcl),
            ("nginx.conf", FileType::Nginx),
            ("build.gradle", FileType::Gradle),
            ("pom.xml", FileType::Maven),
            ("project.nuspec", FileType::NuGet),
            ("analysis.ipynb", FileType::Notebook),
            ("data.csv", FileType::Csv),
            ("table.tsv", FileType::Tsv),
        ];

        for (path, expected) in cases {
            assert_eq!(
                SyntaxHighlighter::get_file_type(Path::new(path)),
                expected,
                "{path}"
            );
        }
    }

    #[test]
    fn detects_third_tier_ecosystem_files() {
        let cases = [
            ("flake.nix", FileType::Nix),
            ("BUILD.bazel", FileType::Bazel),
            ("meson.build", FileType::Meson),
            ("Index.cshtml", FileType::Razor),
            ("paper.tex", FileType::Latex),
            ("openapi.yaml", FileType::OpenApi),
            ("Chart.yaml", FileType::Helm),
            ("api-deployment.yaml", FileType::Kubernetes),
            ("playbook.yml", FileType::Ansible),
            ("report.xlsx", FileType::Spreadsheet),
            ("notes.docx", FileType::Document),
            ("slides.pptx", FileType::Presentation),
            ("events.parquet", FileType::Parquet),
            ("frame.feather", FileType::Feather),
        ];

        for (path, expected) in cases {
            assert_eq!(
                SyntaxHighlighter::get_file_type(Path::new(path)),
                expected,
                "{path}"
            );
        }
    }
}
