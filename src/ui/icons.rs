use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Response, Rounding, Sense, Shape, Stroke, Vec2,
};

use crate::ui::syntax::FileType;

const FOLDER_FILL: Color32 = Color32::from_rgb(232, 185, 83);
const FOLDER_STROKE: Color32 = Color32::from_rgb(163, 117, 25);
const FOLDER_OPEN_FILL: Color32 = Color32::from_rgb(244, 205, 118);
const FILE_FILL: Color32 = Color32::from_rgb(246, 248, 252);
const FILE_STROKE: Color32 = Color32::from_rgb(145, 156, 176);
const FOLDED_CORNER: Color32 = Color32::from_rgb(224, 230, 240);
const SYMBOL_STROKE: f32 = 1.3;

pub fn folder_icon(ui: &mut egui::Ui, open: bool, size: f32) -> Response {
    let desired_size = Vec2::splat(size);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_folder(ui.painter(), rect, open);
    }
    response
}

pub fn file_icon(ui: &mut egui::Ui, file_type: FileType, size: f32) -> Response {
    let desired_size = Vec2::splat(size);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_file(ui.painter(), rect, file_type);
    }
    response
}

pub fn disclosure_button(ui: &mut egui::Ui, open: bool, size: f32) -> Response {
    let desired_size = Vec2::splat(size);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click());
    if ui.is_rect_visible(rect) {
        paint_disclosure(ui.painter(), rect, open, response.hovered());
    }
    response
}

pub fn active_marker(ui: &mut egui::Ui, active: bool, size: f32) -> Response {
    let desired_size = Vec2::splat(size);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::hover());
    if active && ui.is_rect_visible(rect) {
        paint_active_marker(ui.painter(), rect);
    }
    response
}

pub fn file_type_badge(ui: &mut egui::Ui, file_type: FileType) {
    let (label, color) = file_type_style(file_type);
    let text = egui::RichText::new(label)
        .size(10.0)
        .monospace()
        .color(color);
    egui::Frame::none()
        .fill(color.gamma_multiply(0.12))
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.35)))
        .rounding(Rounding::same(5.0))
        .inner_margin(egui::Margin::symmetric(6.0, 2.0))
        .show(ui, |ui| {
            ui.label(text);
        });
}

pub fn file_type_style(file_type: FileType) -> (&'static str, Color32) {
    match file_type {
        FileType::Rust => (file_type.label(), Color32::from_rgb(211, 103, 36)),
        FileType::Toml => (file_type.label(), Color32::from_rgb(97, 104, 117)),
        FileType::Json => (file_type.label(), Color32::from_rgb(201, 148, 0)),
        FileType::Markdown => (file_type.label(), Color32::from_rgb(75, 117, 220)),
        FileType::Text => (file_type.label(), Color32::from_rgb(110, 121, 138)),
        FileType::JavaScript => (file_type.label(), Color32::from_rgb(202, 180, 0)),
        FileType::TypeScript => (file_type.label(), Color32::from_rgb(35, 104, 224)),
        FileType::Python => (file_type.label(), Color32::from_rgb(72, 141, 90)),
        FileType::Html => (file_type.label(), Color32::from_rgb(214, 84, 45)),
        FileType::Css => (file_type.label(), Color32::from_rgb(84, 111, 214)),
        FileType::Xml => (file_type.label(), Color32::from_rgb(143, 88, 185)),
        FileType::Yaml => (file_type.label(), Color32::from_rgb(188, 66, 66)),
        FileType::Shell => (file_type.label(), Color32::from_rgb(72, 141, 90)),
        FileType::PowerShell => (file_type.label(), Color32::from_rgb(44, 117, 188)),
        FileType::Batch => (file_type.label(), Color32::from_rgb(90, 98, 117)),
        FileType::C => (file_type.label(), Color32::from_rgb(74, 114, 181)),
        FileType::Cpp => (file_type.label(), Color32::from_rgb(93, 76, 176)),
        FileType::CSharp => (file_type.label(), Color32::from_rgb(110, 63, 166)),
        FileType::Go => (file_type.label(), Color32::from_rgb(0, 151, 178)),
        FileType::Java => (file_type.label(), Color32::from_rgb(176, 82, 44)),
        FileType::Kotlin => (file_type.label(), Color32::from_rgb(122, 74, 215)),
        FileType::Swift => (file_type.label(), Color32::from_rgb(224, 106, 44)),
        FileType::Php => (file_type.label(), Color32::from_rgb(100, 113, 181)),
        FileType::Ruby => (file_type.label(), Color32::from_rgb(194, 54, 54)),
        FileType::Scala => (file_type.label(), Color32::from_rgb(195, 48, 64)),
        FileType::Lua => (file_type.label(), Color32::from_rgb(76, 92, 171)),
        FileType::Dart => (file_type.label(), Color32::from_rgb(0, 145, 140)),
        FileType::R => (file_type.label(), Color32::from_rgb(65, 103, 171)),
        FileType::Perl => (file_type.label(), Color32::from_rgb(52, 92, 168)),
        FileType::Elixir => (file_type.label(), Color32::from_rgb(106, 72, 170)),
        FileType::Erlang => (file_type.label(), Color32::from_rgb(183, 47, 85)),
        FileType::Zig => (file_type.label(), Color32::from_rgb(224, 143, 37)),
        FileType::Nim => (file_type.label(), Color32::from_rgb(193, 148, 37)),
        FileType::Nix => (file_type.label(), Color32::from_rgb(73, 126, 181)),
        FileType::Bazel => (file_type.label(), Color32::from_rgb(46, 121, 151)),
        FileType::Meson => (file_type.label(), Color32::from_rgb(85, 100, 168)),
        FileType::Ocaml => (file_type.label(), Color32::from_rgb(203, 109, 38)),
        FileType::Haskell => (file_type.label(), Color32::from_rgb(95, 75, 176)),
        FileType::Clojure => (file_type.label(), Color32::from_rgb(74, 156, 95)),
        FileType::Julia => (file_type.label(), Color32::from_rgb(118, 74, 156)),
        FileType::Sql => (file_type.label(), Color32::from_rgb(56, 121, 164)),
        FileType::Docker => (file_type.label(), Color32::from_rgb(38, 115, 210)),
        FileType::Makefile => (file_type.label(), Color32::from_rgb(145, 93, 47)),
        FileType::CMake => (file_type.label(), Color32::from_rgb(58, 111, 159)),
        FileType::Terraform => (file_type.label(), Color32::from_rgb(108, 81, 190)),
        FileType::Hcl => (file_type.label(), Color32::from_rgb(95, 107, 173)),
        FileType::Nginx => (file_type.label(), Color32::from_rgb(33, 151, 81)),
        FileType::Gradle => (file_type.label(), Color32::from_rgb(26, 120, 126)),
        FileType::Maven => (file_type.label(), Color32::from_rgb(173, 73, 61)),
        FileType::NuGet => (file_type.label(), Color32::from_rgb(23, 154, 87)),
        FileType::Razor => (file_type.label(), Color32::from_rgb(118, 65, 184)),
        FileType::Latex => (file_type.label(), Color32::from_rgb(43, 133, 120)),
        FileType::Config => (file_type.label(), Color32::from_rgb(118, 128, 146)),
        FileType::Git => (file_type.label(), Color32::from_rgb(208, 86, 37)),
        FileType::Env => (file_type.label(), Color32::from_rgb(76, 145, 87)),
        FileType::Lock => (file_type.label(), Color32::from_rgb(136, 91, 47)),
        FileType::Proto => (file_type.label(), Color32::from_rgb(111, 121, 56)),
        FileType::GraphQl => (file_type.label(), Color32::from_rgb(194, 61, 147)),
        FileType::OpenApi => (file_type.label(), Color32::from_rgb(52, 141, 176)),
        FileType::Vue => (file_type.label(), Color32::from_rgb(63, 149, 106)),
        FileType::Svelte => (file_type.label(), Color32::from_rgb(217, 91, 43)),
        FileType::Astro => (file_type.label(), Color32::from_rgb(73, 65, 162)),
        FileType::Helm => (file_type.label(), Color32::from_rgb(53, 116, 206)),
        FileType::Kubernetes => (file_type.label(), Color32::from_rgb(57, 104, 214)),
        FileType::Ansible => (file_type.label(), Color32::from_rgb(84, 84, 84)),
        FileType::Notebook => (file_type.label(), Color32::from_rgb(217, 112, 36)),
        FileType::Csv => (file_type.label(), Color32::from_rgb(68, 140, 98)),
        FileType::Tsv => (file_type.label(), Color32::from_rgb(83, 126, 176)),
        FileType::Spreadsheet => (file_type.label(), Color32::from_rgb(49, 135, 79)),
        FileType::Document => (file_type.label(), Color32::from_rgb(59, 103, 188)),
        FileType::Presentation => (file_type.label(), Color32::from_rgb(201, 91, 36)),
        FileType::Parquet => (file_type.label(), Color32::from_rgb(87, 78, 168)),
        FileType::Feather => (file_type.label(), Color32::from_rgb(81, 123, 165)),
        FileType::Image => (file_type.label(), Color32::from_rgb(57, 143, 150)),
        FileType::Svg => (file_type.label(), Color32::from_rgb(219, 146, 36)),
        FileType::Pdf => (file_type.label(), Color32::from_rgb(188, 58, 58)),
        FileType::Archive => (file_type.label(), Color32::from_rgb(119, 101, 62)),
        FileType::Unknown => (file_type.label(), Color32::from_rgb(123, 132, 146)),
    }
}

pub fn icon_glyph_for(file_type: FileType) -> &'static str {
    match icon_glyph(file_type) {
        FileGlyph::Rust => "rust",
        FileGlyph::JavaScript => "javascript",
        FileGlyph::TypeScript => "typescript",
        FileGlyph::Python => "python",
        FileGlyph::Json => "json",
        FileGlyph::Markdown => "markdown",
        FileGlyph::Html => "html",
        FileGlyph::Css => "css",
        FileGlyph::Yaml => "yaml",
        FileGlyph::Docker => "docker",
        FileGlyph::Helm => "helm",
        FileGlyph::Kubernetes => "kubernetes",
        FileGlyph::Vue => "vue",
        FileGlyph::Code => "code",
        FileGlyph::Braces => "braces",
        FileGlyph::Terminal => "terminal",
        FileGlyph::Grid => "grid",
        FileGlyph::Database => "database",
        FileGlyph::Image => "image",
        FileGlyph::Archive => "archive",
        FileGlyph::Document => "document",
        FileGlyph::Notebook => "notebook",
        FileGlyph::Presentation => "presentation",
        FileGlyph::Infrastructure => "infrastructure",
        FileGlyph::Package => "package",
        FileGlyph::Git => "git",
        FileGlyph::Lock => "lock",
        FileGlyph::Api => "api",
    }
}

fn paint_disclosure(painter: &egui::Painter, rect: Rect, open: bool, hovered: bool) {
    let color = if hovered {
        Color32::from_rgb(88, 112, 168)
    } else {
        Color32::from_rgb(118, 128, 146)
    };
    let stroke = Stroke::new(1.0, color);
    let points = if open {
        vec![
            Pos2::new(
                rect.left() + rect.width() * 0.22,
                rect.top() + rect.height() * 0.34,
            ),
            Pos2::new(
                rect.right() - rect.width() * 0.22,
                rect.top() + rect.height() * 0.34,
            ),
            Pos2::new(rect.center().x, rect.bottom() - rect.height() * 0.22),
        ]
    } else {
        vec![
            Pos2::new(
                rect.left() + rect.width() * 0.30,
                rect.top() + rect.height() * 0.22,
            ),
            Pos2::new(rect.right() - rect.width() * 0.24, rect.center().y),
            Pos2::new(
                rect.left() + rect.width() * 0.30,
                rect.bottom() - rect.height() * 0.22,
            ),
        ]
    };
    painter.add(Shape::convex_polygon(
        points,
        color.gamma_multiply(0.18),
        stroke,
    ));
}

fn paint_active_marker(painter: &egui::Painter, rect: Rect) {
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.18;
    let color = Color32::from_rgb(70, 130, 215);
    painter.circle_filled(center, radius + 1.0, color.gamma_multiply(0.2));
    painter.circle_filled(center, radius, color);
}

fn paint_folder(painter: &egui::Painter, rect: Rect, open: bool) {
    let stroke = Stroke::new(1.0, FOLDER_STROKE);
    let fill = if open { FOLDER_OPEN_FILL } else { FOLDER_FILL };
    let rounding = Rounding::same(3.0);

    let tab_height = rect.height() * 0.28;
    let tab_width = rect.width() * 0.42;
    let body_top = rect.top() + tab_height * 0.65;

    let tab_rect = Rect::from_min_max(
        Pos2::new(
            rect.left() + rect.width() * 0.08,
            rect.top() + rect.height() * 0.12,
        ),
        Pos2::new(
            rect.left() + rect.width() * 0.08 + tab_width,
            rect.top() + tab_height,
        ),
    );
    painter.rect(tab_rect, rounding, fill.gamma_multiply(0.95), stroke);

    let body_rect = Rect::from_min_max(
        Pos2::new(rect.left() + rect.width() * 0.06, body_top),
        Pos2::new(
            rect.right() - rect.width() * 0.06,
            rect.bottom() - rect.height() * 0.10,
        ),
    );
    painter.rect(body_rect, rounding, fill, stroke);

    if open {
        let flap = vec![
            Pos2::new(body_rect.left() + 2.0, body_rect.top()),
            Pos2::new(body_rect.right() - 3.0, body_rect.top()),
            Pos2::new(
                body_rect.right() - body_rect.width() * 0.18,
                body_rect.bottom(),
            ),
            Pos2::new(
                body_rect.left() + body_rect.width() * 0.12,
                body_rect.bottom(),
            ),
        ];
        painter.add(Shape::convex_polygon(
            flap,
            fill.gamma_multiply(1.05),
            Stroke::new(1.0, FOLDER_STROKE),
        ));
    }
}

fn paint_file(painter: &egui::Painter, rect: Rect, file_type: FileType) {
    let rounding = Rounding::same(3.0);
    let stroke = Stroke::new(1.0, FILE_STROKE);
    let page_rect = rect.shrink2(Vec2::new(rect.width() * 0.14, rect.height() * 0.08));

    painter.rect(page_rect, rounding, FILE_FILL, stroke);

    let fold = Rect::from_min_max(
        Pos2::new(
            page_rect.right() - page_rect.width() * 0.28,
            page_rect.top(),
        ),
        Pos2::new(
            page_rect.right(),
            page_rect.top() + page_rect.height() * 0.28,
        ),
    );
    painter.add(Shape::convex_polygon(
        vec![fold.left_top(), fold.right_top(), fold.right_bottom()],
        FOLDED_CORNER,
        stroke,
    ));

    let (_, badge_color) = file_type_style(file_type);
    let bar_rect = Rect::from_min_max(
        Pos2::new(
            page_rect.left() + 3.0,
            page_rect.bottom() - page_rect.height() * 0.22,
        ),
        Pos2::new(page_rect.right() - 3.0, page_rect.bottom() - 3.0),
    );
    painter.rect_filled(
        bar_rect,
        Rounding::same(2.0),
        badge_color.gamma_multiply(0.95),
    );

    let symbol_rect = Rect::from_min_max(
        Pos2::new(page_rect.left() + 3.5, page_rect.top() + 3.5),
        Pos2::new(page_rect.right() - 4.0, bar_rect.top() - 2.5),
    );
    paint_file_symbol(
        painter,
        symbol_rect,
        file_type,
        badge_color.gamma_multiply(0.95),
    );
}

fn paint_file_symbol(painter: &egui::Painter, rect: Rect, file_type: FileType, color: Color32) {
    match icon_glyph(file_type) {
        FileGlyph::Rust => paint_rust_glyph(painter, rect, color),
        FileGlyph::JavaScript => paint_javascript_glyph(painter, rect, color),
        FileGlyph::TypeScript => paint_typescript_glyph(painter, rect, color),
        FileGlyph::Python => paint_python_glyph(painter, rect, color),
        FileGlyph::Json => paint_json_glyph(painter, rect, color),
        FileGlyph::Markdown => paint_markdown_glyph(painter, rect, color),
        FileGlyph::Html => paint_html_glyph(painter, rect, color),
        FileGlyph::Css => paint_css_glyph(painter, rect, color),
        FileGlyph::Yaml => paint_yaml_glyph(painter, rect, color),
        FileGlyph::Docker => paint_docker_glyph(painter, rect, color),
        FileGlyph::Helm => paint_helm_glyph(painter, rect, color),
        FileGlyph::Kubernetes => paint_kubernetes_glyph(painter, rect, color),
        FileGlyph::Vue => paint_vue_glyph(painter, rect, color),
        FileGlyph::Code => paint_code_glyph(painter, rect, color),
        FileGlyph::Braces => paint_braces_glyph(painter, rect, color),
        FileGlyph::Terminal => paint_terminal_glyph(painter, rect, color),
        FileGlyph::Grid => paint_grid_glyph(painter, rect, color),
        FileGlyph::Database => paint_database_glyph(painter, rect, color),
        FileGlyph::Image => paint_image_glyph(painter, rect, color),
        FileGlyph::Archive => paint_archive_glyph(painter, rect, color),
        FileGlyph::Document => paint_document_glyph(painter, rect, color),
        FileGlyph::Notebook => paint_notebook_glyph(painter, rect, color),
        FileGlyph::Presentation => paint_presentation_glyph(painter, rect, color),
        FileGlyph::Infrastructure => paint_infra_glyph(painter, rect, color),
        FileGlyph::Package => paint_package_glyph(painter, rect, color),
        FileGlyph::Git => paint_git_glyph(painter, rect, color),
        FileGlyph::Lock => paint_lock_glyph(painter, rect, color),
        FileGlyph::Api => paint_api_glyph(painter, rect, color),
    }
}

fn icon_glyph(file_type: FileType) -> FileGlyph {
    match file_type {
        FileType::Rust => FileGlyph::Rust,
        FileType::JavaScript => FileGlyph::JavaScript,
        FileType::TypeScript => FileGlyph::TypeScript,
        FileType::Python => FileGlyph::Python,
        FileType::Json => FileGlyph::Json,
        FileType::Markdown => FileGlyph::Markdown,
        FileType::Html => FileGlyph::Html,
        FileType::Css => FileGlyph::Css,
        FileType::Yaml => FileGlyph::Yaml,
        FileType::Docker => FileGlyph::Docker,
        FileType::Helm => FileGlyph::Helm,
        FileType::Kubernetes => FileGlyph::Kubernetes,
        FileType::Vue => FileGlyph::Vue,
        FileType::C
        | FileType::Cpp
        | FileType::CSharp
        | FileType::Go
        | FileType::Java
        | FileType::Kotlin
        | FileType::Swift
        | FileType::Php
        | FileType::Ruby
        | FileType::Scala
        | FileType::Lua
        | FileType::Dart
        | FileType::R
        | FileType::Perl
        | FileType::Elixir
        | FileType::Erlang
        | FileType::Zig
        | FileType::Nim
        | FileType::Ocaml
        | FileType::Haskell
        | FileType::Clojure
        | FileType::Julia
        | FileType::Razor => FileGlyph::Code,
        FileType::Toml
        | FileType::Xml
        | FileType::Config
        | FileType::Env
        | FileType::Hcl
        | FileType::Terraform
        | FileType::Nix => FileGlyph::Braces,
        FileType::Shell | FileType::PowerShell | FileType::Batch => FileGlyph::Terminal,
        FileType::Csv
        | FileType::Tsv
        | FileType::Spreadsheet
        | FileType::Parquet
        | FileType::Feather => FileGlyph::Grid,
        FileType::Sql => FileGlyph::Database,
        FileType::Image | FileType::Svg => FileGlyph::Image,
        FileType::Archive => FileGlyph::Archive,
        FileType::Text | FileType::Document | FileType::Pdf | FileType::Latex => {
            FileGlyph::Document
        }
        FileType::Notebook => FileGlyph::Notebook,
        FileType::Presentation => FileGlyph::Presentation,
        FileType::Ansible | FileType::Nginx => FileGlyph::Infrastructure,
        FileType::Makefile
        | FileType::CMake
        | FileType::Gradle
        | FileType::Maven
        | FileType::NuGet
        | FileType::Bazel
        | FileType::Meson => FileGlyph::Package,
        FileType::Git => FileGlyph::Git,
        FileType::Lock => FileGlyph::Lock,
        FileType::Proto
        | FileType::GraphQl
        | FileType::OpenApi
        | FileType::Svelte
        | FileType::Astro => FileGlyph::Api,
        FileType::Unknown => FileGlyph::Document,
    }
}

#[derive(Clone, Copy)]
enum FileGlyph {
    Rust,
    JavaScript,
    TypeScript,
    Python,
    Json,
    Markdown,
    Html,
    Css,
    Yaml,
    Docker,
    Helm,
    Kubernetes,
    Vue,
    Code,
    Braces,
    Terminal,
    Grid,
    Database,
    Image,
    Archive,
    Document,
    Notebook,
    Presentation,
    Infrastructure,
    Package,
    Git,
    Lock,
    Api,
}

fn paint_rust_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.22;
    painter.circle_stroke(center, radius, stroke);
    for i in 0..6 {
        let angle = i as f32 * std::f32::consts::TAU / 6.0;
        let dir = Vec2::angled(angle);
        let inner = center + dir * (radius + 0.6);
        let outer = center + dir * (radius + 3.0);
        painter.line_segment([inner, outer], stroke);
    }
    painter.circle_filled(center, 1.6, color);
}

fn paint_javascript_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let frame = rect.shrink2(Vec2::new(rect.width() * 0.10, rect.height() * 0.12));
    painter.rect_stroke(frame, Rounding::same(1.2), stroke);

    let j_x = frame.left() + frame.width() * 0.34;
    let top_y = frame.top() + frame.height() * 0.22;
    let bottom_y = frame.bottom() - frame.height() * 0.22;
    painter.line_segment(
        [
            Pos2::new(j_x - 1.8, top_y),
            Pos2::new(j_x + frame.width() * 0.10, top_y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(j_x + frame.width() * 0.05, top_y),
            Pos2::new(j_x + frame.width() * 0.05, bottom_y - 1.5),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(j_x + frame.width() * 0.05, bottom_y - 1.5),
            Pos2::new(j_x - frame.width() * 0.08, bottom_y),
        ],
        stroke,
    );

    let sx0 = frame.left() + frame.width() * 0.58;
    let sx1 = frame.right() - frame.width() * 0.16;
    let sy0 = frame.top() + frame.height() * 0.34;
    let sy1 = frame.center().y;
    let sy2 = frame.bottom() - frame.height() * 0.18;
    painter.line_segment([Pos2::new(sx0, sy0), Pos2::new(sx1, sy0)], stroke);
    painter.line_segment([Pos2::new(sx0, sy0), Pos2::new(sx0, sy1)], stroke);
    painter.line_segment([Pos2::new(sx0, sy1), Pos2::new(sx1, sy1)], stroke);
    painter.line_segment([Pos2::new(sx1, sy1), Pos2::new(sx1, sy2)], stroke);
    painter.line_segment([Pos2::new(sx0, sy2), Pos2::new(sx1, sy2)], stroke);
}

fn paint_typescript_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(SYMBOL_STROKE, color);
    let frame = rect.shrink2(Vec2::new(rect.width() * 0.10, rect.height() * 0.12));
    painter.rect_stroke(frame, Rounding::same(1.2), stroke);
    let top_y = frame.top() + frame.height() * 0.22;
    let mid_x = frame.left() + frame.width() * 0.42;
    painter.line_segment(
        [
            Pos2::new(frame.left() + frame.width() * 0.18, top_y),
            Pos2::new(frame.right() - frame.width() * 0.18, top_y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(mid_x, top_y),
            Pos2::new(mid_x, frame.bottom() - frame.height() * 0.18),
        ],
        stroke,
    );
    let right_x = frame.right() - frame.width() * 0.22;
    let s_top = frame.top() + frame.height() * 0.38;
    let s_mid = frame.center().y;
    let s_bottom = frame.bottom() - frame.height() * 0.18;
    painter.line_segment(
        [Pos2::new(mid_x + 2.5, s_top), Pos2::new(right_x, s_top)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(mid_x + 2.5, s_top), Pos2::new(mid_x + 2.5, s_mid)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(mid_x + 2.5, s_mid), Pos2::new(right_x, s_mid)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(right_x, s_mid), Pos2::new(right_x, s_bottom)],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(mid_x + 2.5, s_bottom),
            Pos2::new(right_x, s_bottom),
        ],
        stroke,
    );
}

fn paint_python_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let upper = Rect::from_min_max(
        Pos2::new(
            rect.left() + rect.width() * 0.16,
            rect.top() + rect.height() * 0.18,
        ),
        Pos2::new(
            rect.center().x + rect.width() * 0.10,
            rect.center().y + rect.height() * 0.02,
        ),
    );
    let lower = Rect::from_min_max(
        Pos2::new(
            rect.center().x - rect.width() * 0.10,
            rect.center().y - rect.height() * 0.02,
        ),
        Pos2::new(
            rect.right() - rect.width() * 0.16,
            rect.bottom() - rect.height() * 0.16,
        ),
    );
    painter.rect_filled(upper, Rounding::same(3.0), color.gamma_multiply(0.20));
    painter.rect_filled(lower, Rounding::same(3.0), color.gamma_multiply(0.32));
    painter.rect_stroke(upper, Rounding::same(3.0), stroke);
    painter.rect_stroke(lower, Rounding::same(3.0), stroke);
    painter.circle_filled(
        Pos2::new(
            upper.right() - upper.width() * 0.18,
            upper.top() + upper.height() * 0.34,
        ),
        1.2,
        color,
    );
    painter.circle_filled(
        Pos2::new(
            lower.left() + lower.width() * 0.18,
            lower.bottom() - lower.height() * 0.34,
        ),
        1.2,
        color,
    );
    painter.line_segment(
        [
            Pos2::new(upper.left() + upper.width() * 0.55, upper.bottom()),
            Pos2::new(lower.left() + lower.width() * 0.45, lower.top()),
        ],
        stroke,
    );
}

fn paint_json_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    painter.text(
        Pos2::new(rect.left() + rect.width() * 0.26, rect.center().y),
        Align2::CENTER_CENTER,
        "{",
        FontId::monospace((rect.height() * 0.56).max(7.5)),
        color,
    );
    painter.text(
        Pos2::new(rect.right() - rect.width() * 0.26, rect.center().y),
        Align2::CENTER_CENTER,
        "}",
        FontId::monospace((rect.height() * 0.56).max(7.5)),
        color,
    );
    for y in [
        rect.top() + rect.height() * 0.30,
        rect.center().y,
        rect.bottom() - rect.height() * 0.22,
    ] {
        painter.circle_filled(Pos2::new(rect.center().x, y), 1.4, color);
    }
    painter.line_segment(
        [
            Pos2::new(rect.center().x, rect.top() + rect.height() * 0.34),
            Pos2::new(rect.center().x, rect.bottom() - rect.height() * 0.26),
        ],
        Stroke::new(0.8, color.gamma_multiply(0.6)),
    );
}

fn paint_markdown_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let left = rect.left() + rect.width() * 0.18;
    let right = rect.right() - rect.width() * 0.16;
    let top = rect.top() + rect.height() * 0.24;
    let hash_x1 = left;
    let hash_x2 = left + rect.width() * 0.12;
    let hash_y1 = top;
    let hash_y2 = top + rect.height() * 0.22;
    painter.line_segment(
        [Pos2::new(hash_x1, hash_y1), Pos2::new(hash_x1, hash_y2)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(hash_x2, hash_y1), Pos2::new(hash_x2, hash_y2)],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(hash_x1 - 1.0, top + rect.height() * 0.07),
            Pos2::new(hash_x2 + 1.0, top + rect.height() * 0.07),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(hash_x1 - 1.0, top + rect.height() * 0.15),
            Pos2::new(hash_x2 + 1.0, top + rect.height() * 0.15),
        ],
        stroke,
    );
    for (idx, y) in [
        top + rect.height() * 0.04,
        top + rect.height() * 0.18,
        top + rect.height() * 0.34,
    ]
    .iter()
    .enumerate()
    {
        let start = left + rect.width() * 0.24;
        let end = if idx == 2 {
            right - rect.width() * 0.12
        } else {
            right
        };
        painter.line_segment([Pos2::new(start, *y), Pos2::new(end, *y)], stroke);
    }
}

fn paint_html_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(SYMBOL_STROKE, color);
    let left = rect.left() + rect.width() * 0.18;
    let right = rect.right() - rect.width() * 0.18;
    let top = rect.top() + rect.height() * 0.28;
    let bottom = rect.bottom() - rect.height() * 0.22;
    let mid_x = rect.center().x;
    let mid_y = rect.center().y;

    painter.line_segment(
        [Pos2::new(left + 2.0, mid_y), Pos2::new(mid_x - 2.5, top)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(left + 2.0, mid_y), Pos2::new(mid_x - 2.5, bottom)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(right - 2.0, mid_y), Pos2::new(mid_x + 2.5, top)],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(right - 2.0, mid_y),
            Pos2::new(mid_x + 2.5, bottom),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(mid_x + 1.6, top - 0.2),
            Pos2::new(mid_x - 1.6, bottom + 0.2),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(left + 1.0, rect.bottom() - rect.height() * 0.10),
            Pos2::new(right - 1.0, rect.bottom() - rect.height() * 0.10),
        ],
        Stroke::new(0.9, color.gamma_multiply(0.6)),
    );
}

fn paint_css_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let points = vec![
        Pos2::new(rect.center().x, rect.top() + rect.height() * 0.14),
        Pos2::new(
            rect.right() - rect.width() * 0.18,
            rect.top() + rect.height() * 0.24,
        ),
        Pos2::new(
            rect.right() - rect.width() * 0.24,
            rect.bottom() - rect.height() * 0.14,
        ),
        Pos2::new(rect.center().x, rect.bottom() - rect.height() * 0.04),
        Pos2::new(
            rect.left() + rect.width() * 0.24,
            rect.bottom() - rect.height() * 0.14,
        ),
        Pos2::new(
            rect.left() + rect.width() * 0.18,
            rect.top() + rect.height() * 0.24,
        ),
    ];
    painter.add(Shape::convex_polygon(
        points,
        color.gamma_multiply(0.14),
        stroke,
    ));
    let left = rect.left() + rect.width() * 0.30;
    let y0 = rect.top() + rect.height() * 0.34;
    let y1 = rect.center().y;
    let y2 = rect.bottom() - rect.height() * 0.24;
    painter.line_segment(
        [
            Pos2::new(left, y0),
            Pos2::new(rect.right() - rect.width() * 0.26, y0),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(left, y1),
            Pos2::new(rect.right() - rect.width() * 0.32, y1),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(left, y2),
            Pos2::new(rect.right() - rect.width() * 0.38, y2),
        ],
        stroke,
    );
}

fn paint_yaml_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let x0 = rect.left() + rect.width() * 0.24;
    let x1 = rect.left() + rect.width() * 0.38;
    let line_end = rect.right() - rect.width() * 0.16;
    for (idx, y) in [
        rect.top() + rect.height() * 0.28,
        rect.center().y,
        rect.bottom() - rect.height() * 0.22,
    ]
    .iter()
    .enumerate()
    {
        painter.circle_filled(Pos2::new(x0, *y), 1.5, color);
        painter.line_segment([Pos2::new(x0 + 2.0, *y), Pos2::new(x1, *y)], stroke);
        let end = line_end - idx as f32 * rect.width() * 0.08;
        painter.line_segment([Pos2::new(x1 + 1.0, *y), Pos2::new(end, *y)], stroke);
    }
}

fn paint_docker_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let cell = rect.width() * 0.13;
    let start_x = rect.left() + rect.width() * 0.14;
    let top_y = rect.top() + rect.height() * 0.26;
    for row in 0..2 {
        let cols = if row == 0 { 4 } else { 3 };
        let offset = if row == 0 { 0.0 } else { cell * 0.55 };
        for col in 0..cols {
            let x = start_x + offset + col as f32 * (cell + 1.6);
            let y = top_y + row as f32 * (cell + 2.2);
            let box_rect =
                Rect::from_min_max(Pos2::new(x, y), Pos2::new(x + cell, y + cell * 0.72));
            painter.rect_filled(box_rect, Rounding::same(1.0), color.gamma_multiply(0.24));
            painter.rect_stroke(box_rect, Rounding::same(1.0), stroke);
        }
    }
    let hull_y = rect.bottom() - rect.height() * 0.22;
    painter.line_segment(
        [
            Pos2::new(start_x - 1.0, hull_y),
            Pos2::new(rect.right() - rect.width() * 0.18, hull_y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(rect.right() - rect.width() * 0.24, hull_y),
            Pos2::new(
                rect.right() - rect.width() * 0.18,
                hull_y - rect.height() * 0.06,
            ),
        ],
        stroke,
    );
}

fn paint_helm_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let mast_x = rect.left() + rect.width() * 0.42;
    let mast_top = rect.top() + rect.height() * 0.20;
    let mast_bottom = rect.bottom() - rect.height() * 0.18;
    painter.line_segment(
        [Pos2::new(mast_x, mast_top), Pos2::new(mast_x, mast_bottom)],
        stroke,
    );
    painter.add(Shape::convex_polygon(
        vec![
            Pos2::new(mast_x, mast_top + 1.5),
            Pos2::new(rect.right() - rect.width() * 0.16, rect.center().y),
            Pos2::new(mast_x, rect.center().y + rect.height() * 0.06),
        ],
        color.gamma_multiply(0.24),
        stroke,
    ));
    painter.line_segment(
        [
            Pos2::new(rect.left() + rect.width() * 0.18, mast_bottom),
            Pos2::new(rect.right() - rect.width() * 0.16, mast_bottom),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(rect.left() + rect.width() * 0.26, mast_bottom + 1.8),
            Pos2::new(rect.right() - rect.width() * 0.22, mast_bottom + 1.8),
        ],
        Stroke::new(0.9, color.gamma_multiply(0.65)),
    );
}

fn paint_kubernetes_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.24;
    painter.circle_stroke(center, radius, stroke);
    for i in 0..6 {
        let angle = i as f32 * std::f32::consts::TAU / 6.0 - 0.3;
        let dir = Vec2::angled(angle);
        let end = center + dir * (radius + 3.0);
        painter.line_segment([center, end], stroke);
        painter.circle_filled(end, 1.1, color);
    }
    painter.circle_filled(center, 1.5, color);
}

fn paint_vue_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let outer = vec![
        Pos2::new(
            rect.left() + rect.width() * 0.18,
            rect.top() + rect.height() * 0.24,
        ),
        Pos2::new(
            rect.left() + rect.width() * 0.34,
            rect.top() + rect.height() * 0.24,
        ),
        Pos2::new(rect.center().x, rect.bottom() - rect.height() * 0.16),
        Pos2::new(
            rect.right() - rect.width() * 0.34,
            rect.top() + rect.height() * 0.24,
        ),
        Pos2::new(
            rect.right() - rect.width() * 0.18,
            rect.top() + rect.height() * 0.24,
        ),
        Pos2::new(rect.center().x, rect.bottom() - rect.height() * 0.04),
    ];
    painter.add(Shape::convex_polygon(
        outer,
        color.gamma_multiply(0.18),
        Stroke::new(1.0, color),
    ));

    let inner_color = color.gamma_multiply(0.72);
    let inner = vec![
        Pos2::new(
            rect.left() + rect.width() * 0.32,
            rect.top() + rect.height() * 0.26,
        ),
        Pos2::new(
            rect.left() + rect.width() * 0.42,
            rect.top() + rect.height() * 0.26,
        ),
        Pos2::new(rect.center().x, rect.bottom() - rect.height() * 0.22),
        Pos2::new(
            rect.right() - rect.width() * 0.42,
            rect.top() + rect.height() * 0.26,
        ),
        Pos2::new(
            rect.right() - rect.width() * 0.32,
            rect.top() + rect.height() * 0.26,
        ),
        Pos2::new(rect.center().x, rect.bottom() - rect.height() * 0.10),
    ];
    painter.add(Shape::convex_polygon(
        inner,
        inner_color.gamma_multiply(0.18),
        Stroke::new(1.0, inner_color),
    ));
}

fn paint_code_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(SYMBOL_STROKE, color);
    let mid_y = rect.center().y;
    let left = rect.left() + rect.width() * 0.24;
    let right = rect.right() - rect.width() * 0.24;
    let top = rect.top() + rect.height() * 0.24;
    let bottom = rect.bottom() - rect.height() * 0.24;
    let mid_x = rect.center().x;

    painter.line_segment(
        [Pos2::new(left, mid_y), Pos2::new(mid_x - 2.0, top)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(left, mid_y), Pos2::new(mid_x - 2.0, bottom)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(right, mid_y), Pos2::new(mid_x + 2.0, top)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(right, mid_y), Pos2::new(mid_x + 2.0, bottom)],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(mid_x + 1.5, top - 0.5),
            Pos2::new(mid_x - 1.5, bottom + 0.5),
        ],
        stroke,
    );
}

fn paint_braces_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "{}",
        FontId::monospace((rect.height() * 0.55).max(7.5)),
        color,
    );
}

fn paint_terminal_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(SYMBOL_STROKE, color);
    let shell_rect = rect.shrink2(Vec2::new(rect.width() * 0.05, rect.height() * 0.12));
    painter.rect_stroke(shell_rect, Rounding::same(1.5), stroke);
    painter.line_segment(
        [
            Pos2::new(shell_rect.left() + 2.5, shell_rect.center().y - 1.5),
            Pos2::new(
                shell_rect.left() + shell_rect.width() * 0.32,
                shell_rect.center().y,
            ),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(shell_rect.left() + 2.5, shell_rect.center().y + 1.5),
            Pos2::new(
                shell_rect.left() + shell_rect.width() * 0.32,
                shell_rect.center().y,
            ),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(
                shell_rect.left() + shell_rect.width() * 0.45,
                shell_rect.center().y + 2.0,
            ),
            Pos2::new(shell_rect.right() - 2.5, shell_rect.center().y + 2.0),
        ],
        stroke,
    );
}

fn paint_grid_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let grid = rect.shrink2(Vec2::new(rect.width() * 0.08, rect.height() * 0.12));
    painter.rect_stroke(grid, Rounding::same(1.5), stroke);
    let col1 = grid.left() + grid.width() * 0.33;
    let col2 = grid.left() + grid.width() * 0.66;
    let row1 = grid.top() + grid.height() * 0.33;
    let row2 = grid.top() + grid.height() * 0.66;
    for x in [col1, col2] {
        painter.line_segment(
            [Pos2::new(x, grid.top()), Pos2::new(x, grid.bottom())],
            stroke,
        );
    }
    for y in [row1, row2] {
        painter.line_segment(
            [Pos2::new(grid.left(), y), Pos2::new(grid.right(), y)],
            stroke,
        );
    }
}

fn paint_database_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let top = rect.top() + rect.height() * 0.18;
    let bottom = rect.bottom() - rect.height() * 0.14;
    let left = rect.left() + rect.width() * 0.18;
    let right = rect.right() - rect.width() * 0.18;
    let rx = (right - left) * 0.5;
    let cx = rect.center().x;

    painter.circle_stroke(Pos2::new(cx, top + 1.2), rx, stroke);
    painter.line_segment(
        [Pos2::new(left, top + 1.2), Pos2::new(left, bottom - 1.2)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(right, top + 1.2), Pos2::new(right, bottom - 1.2)],
        stroke,
    );
    painter.circle_stroke(Pos2::new(cx, bottom - 1.2), rx, stroke);
    painter.line_segment(
        [
            Pos2::new(left + 1.0, rect.center().y),
            Pos2::new(right - 1.0, rect.center().y),
        ],
        stroke,
    );
}

fn paint_image_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let frame = rect.shrink2(Vec2::new(rect.width() * 0.08, rect.height() * 0.10));
    painter.rect_stroke(frame, Rounding::same(1.5), stroke);
    painter.circle_filled(
        Pos2::new(
            frame.right() - frame.width() * 0.18,
            frame.top() + frame.height() * 0.22,
        ),
        1.5,
        color,
    );
    painter.add(Shape::convex_polygon(
        vec![
            Pos2::new(frame.left() + 1.5, frame.bottom() - 1.5),
            Pos2::new(
                frame.left() + frame.width() * 0.36,
                frame.top() + frame.height() * 0.52,
            ),
            Pos2::new(
                frame.left() + frame.width() * 0.56,
                frame.bottom() - frame.height() * 0.28,
            ),
            Pos2::new(frame.right() - 1.5, frame.bottom() - 1.5),
        ],
        color.gamma_multiply(0.20),
        stroke,
    ));
}

fn paint_archive_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let box_rect = rect.shrink2(Vec2::new(rect.width() * 0.12, rect.height() * 0.12));
    painter.rect_stroke(box_rect, Rounding::same(1.5), stroke);
    let mid_y = box_rect.center().y;
    painter.line_segment(
        [
            Pos2::new(box_rect.left(), mid_y),
            Pos2::new(box_rect.right(), mid_y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(box_rect.center().x, box_rect.top() + 2.0),
            Pos2::new(box_rect.center().x, box_rect.bottom() - 2.0),
        ],
        Stroke::new(1.0, color.gamma_multiply(0.75)),
    );
}

fn paint_document_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let left = rect.left() + rect.width() * 0.18;
    let right = rect.right() - rect.width() * 0.14;
    let top = rect.top() + rect.height() * 0.24;
    let step = rect.height() * 0.18;
    for i in 0..3 {
        let y = top + step * i as f32;
        let len = if i == 2 {
            right - rect.width() * 0.18
        } else {
            right
        };
        painter.line_segment([Pos2::new(left, y), Pos2::new(len, y)], stroke);
    }
}

fn paint_notebook_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let note = rect.shrink2(Vec2::new(rect.width() * 0.08, rect.height() * 0.10));
    painter.rect_stroke(note, Rounding::same(1.5), stroke);
    let spiral_x = note.left() + note.width() * 0.18;
    painter.line_segment(
        [
            Pos2::new(spiral_x, note.top()),
            Pos2::new(spiral_x, note.bottom()),
        ],
        stroke,
    );
    for i in 0..3 {
        let y = note.top() + note.height() * (0.22 + i as f32 * 0.24);
        painter.circle_stroke(Pos2::new(spiral_x, y), 1.2, stroke);
        painter.line_segment(
            [
                Pos2::new(spiral_x + 3.0, y),
                Pos2::new(note.right() - 2.0, y),
            ],
            stroke,
        );
    }
}

fn paint_presentation_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let frame = rect.shrink2(Vec2::new(rect.width() * 0.10, rect.height() * 0.12));
    painter.rect_stroke(frame, Rounding::same(1.5), stroke);
    let base_y = frame.bottom() - frame.height() * 0.12;
    let bar_w = frame.width() * 0.14;
    for (idx, h) in [0.28, 0.48, 0.72].iter().enumerate() {
        let x = frame.left() + frame.width() * (0.18 + idx as f32 * 0.22);
        let bar = Rect::from_min_max(
            Pos2::new(x, base_y - frame.height() * *h),
            Pos2::new(x + bar_w, base_y),
        );
        painter.rect_filled(
            bar,
            Rounding::same(1.0),
            color.gamma_multiply(0.28 + idx as f32 * 0.18),
        );
        painter.rect_stroke(bar, Rounding::same(1.0), stroke);
    }
}

fn paint_infra_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let top = Pos2::new(rect.center().x, rect.top() + rect.height() * 0.14);
    let upper_left = Pos2::new(
        rect.left() + rect.width() * 0.24,
        rect.top() + rect.height() * 0.33,
    );
    let upper_right = Pos2::new(
        rect.right() - rect.width() * 0.24,
        rect.top() + rect.height() * 0.33,
    );
    let lower_right = Pos2::new(
        rect.right() - rect.width() * 0.24,
        rect.bottom() - rect.height() * 0.18,
    );
    let lower_left = Pos2::new(
        rect.left() + rect.width() * 0.24,
        rect.bottom() - rect.height() * 0.18,
    );
    let lower_mid = Pos2::new(rect.center().x, rect.bottom() - rect.height() * 0.05);
    painter.add(Shape::convex_polygon(
        vec![
            top,
            upper_right,
            lower_right,
            lower_mid,
            lower_left,
            upper_left,
        ],
        color.gamma_multiply(0.16),
        stroke,
    ));
    painter.line_segment(
        [upper_left, lower_right],
        Stroke::new(1.0, color.gamma_multiply(0.65)),
    );
    painter.line_segment(
        [upper_right, lower_left],
        Stroke::new(1.0, color.gamma_multiply(0.65)),
    );
}

fn paint_package_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let box_rect = rect.shrink2(Vec2::new(rect.width() * 0.12, rect.height() * 0.12));
    painter.rect_stroke(box_rect, Rounding::same(1.5), stroke);
    painter.line_segment(
        [
            Pos2::new(box_rect.left(), box_rect.top() + box_rect.height() * 0.32),
            Pos2::new(box_rect.center().x, box_rect.center().y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(box_rect.right(), box_rect.top() + box_rect.height() * 0.32),
            Pos2::new(box_rect.center().x, box_rect.center().y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(box_rect.center().x, box_rect.center().y),
            Pos2::new(box_rect.center().x, box_rect.bottom()),
        ],
        stroke,
    );
}

fn paint_git_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let a = Pos2::new(rect.left() + rect.width() * 0.28, rect.center().y);
    let b = Pos2::new(rect.center().x, rect.top() + rect.height() * 0.26);
    let c = Pos2::new(rect.right() - rect.width() * 0.24, rect.center().y);
    let d = Pos2::new(rect.center().x, rect.bottom() - rect.height() * 0.20);
    painter.line_segment([a, b], stroke);
    painter.line_segment([b, c], stroke);
    painter.line_segment([b, d], stroke);
    for p in [a, b, c, d] {
        painter.circle_filled(p, 1.8, color);
    }
}

fn paint_lock_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let body = Rect::from_min_max(
        Pos2::new(
            rect.left() + rect.width() * 0.26,
            rect.top() + rect.height() * 0.44,
        ),
        Pos2::new(
            rect.right() - rect.width() * 0.26,
            rect.bottom() - rect.height() * 0.12,
        ),
    );
    painter.rect_stroke(body, Rounding::same(1.5), stroke);
    let center = Pos2::new(rect.center().x, body.top() + 1.0);
    painter.circle_stroke(center, body.width() * 0.28, stroke);
    painter.line_segment(
        [
            Pos2::new(center.x - body.width() * 0.28, center.y),
            Pos2::new(center.x - body.width() * 0.28, body.top() + 1.0),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(center.x + body.width() * 0.28, center.y),
            Pos2::new(center.x + body.width() * 0.28, body.top() + 1.0),
        ],
        stroke,
    );
}

fn paint_api_glyph(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let left = Pos2::new(rect.left() + rect.width() * 0.26, rect.center().y);
    let top_right = Pos2::new(
        rect.right() - rect.width() * 0.26,
        rect.top() + rect.height() * 0.28,
    );
    let bottom_right = Pos2::new(
        rect.right() - rect.width() * 0.26,
        rect.bottom() - rect.height() * 0.20,
    );
    let center = Pos2::new(rect.center().x, rect.center().y);
    painter.line_segment([left, center], stroke);
    painter.line_segment([center, top_right], stroke);
    painter.line_segment([center, bottom_right], stroke);
    for p in [left, center, top_right, bottom_right] {
        painter.circle_filled(p, 1.7, color);
    }
}

#[cfg(test)]
mod tests {
    use super::icon_glyph_for;
    use crate::ui::syntax::FileType;

    #[test]
    fn returns_dedicated_glyphs_for_high_frequency_types() {
        assert_eq!(icon_glyph_for(FileType::Rust), "rust");
        assert_eq!(icon_glyph_for(FileType::JavaScript), "javascript");
        assert_eq!(icon_glyph_for(FileType::TypeScript), "typescript");
        assert_eq!(icon_glyph_for(FileType::Python), "python");
        assert_eq!(icon_glyph_for(FileType::Json), "json");
        assert_eq!(icon_glyph_for(FileType::Markdown), "markdown");
        assert_eq!(icon_glyph_for(FileType::Html), "html");
        assert_eq!(icon_glyph_for(FileType::Css), "css");
        assert_eq!(icon_glyph_for(FileType::Yaml), "yaml");
        assert_eq!(icon_glyph_for(FileType::Vue), "vue");
        assert_eq!(icon_glyph_for(FileType::Docker), "docker");
        assert_eq!(icon_glyph_for(FileType::Helm), "helm");
        assert_eq!(icon_glyph_for(FileType::Kubernetes), "kubernetes");
    }

    #[test]
    fn keeps_family_glyphs_for_broader_categories() {
        assert_eq!(icon_glyph_for(FileType::Go), "code");
        assert_eq!(icon_glyph_for(FileType::Toml), "braces");
        assert_eq!(icon_glyph_for(FileType::Sql), "database");
        assert_eq!(icon_glyph_for(FileType::Shell), "terminal");
        assert_eq!(icon_glyph_for(FileType::OpenApi), "api");
    }
}
