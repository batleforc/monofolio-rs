use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use image::ImageReader;
use image::codecs::jpeg::JpegEncoder;
use mermaid_rs_renderer::{
    LayoutConfig, RenderOptions, Theme, render_with_options as render_mermaid_svg,
};
use sha2::{Digest, Sha256};

use crate::markdown::{MarkdownNode, node_text};

use super::{
    ContentDatabase, ContentDatabaseError, ContentOutputBundle, copy_file_to_bundle,
    media_reference_to_relative_path, public_media_url, public_mermaid_url, safe_relative_path,
    write_file_atomically,
};

/// First 16 hex chars of the SHA-256 of `parts`, for stable generated file names.
fn short_sha256_hex(parts: &[&[u8]]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part);
    }
    hasher
        .finalize()
        .iter()
        .take(8)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn rewrite_media_urls_in_nodes(
    nodes: &mut [MarkdownNode],
    content_media_root: &Path,
    bundle_media_root: &Path,
) -> Result<(), ContentDatabaseError> {
    for node in nodes {
        if (node.kind == "image" || node.kind == "link")
            && node.attrs.contains_key("url")
            && let Some(current) = node.attrs.get("url").cloned()
            && let Some(relative_path) = media_reference_to_relative_path(&current)
        {
            let src = content_media_root.join(&relative_path);
            let dst = bundle_media_root.join(&relative_path);
            copy_media_file(&src, &dst)?;
            node.attrs
                .insert("url".to_string(), public_media_url(&relative_path));
        }

        rewrite_media_urls_in_nodes(&mut node.children, content_media_root, bundle_media_root)?;
    }

    Ok(())
}

fn collect_non_history_media_refs_in_home_yaml(
    value: &yaml_serde::Value,
    refs: &mut BTreeSet<String>,
) {
    match value {
        yaml_serde::Value::String(raw) => {
            if let Some(relative_path) = media_reference_to_relative_path(raw) {
                refs.insert(relative_path);
            }
        }
        yaml_serde::Value::Sequence(items) => {
            for item in items {
                collect_non_history_media_refs_in_home_yaml(item, refs);
            }
        }
        yaml_serde::Value::Mapping(map) => {
            for (key, value) in map {
                if let yaml_serde::Value::String(key_str) = key {
                    // Their imgUrl become 40x40 thumbnails, the full-size file is not shipped.
                    if key_str == "history" || key_str == "usefulLinks" {
                        if let yaml_serde::Value::Sequence(entries) = value {
                            for entry in entries {
                                if let yaml_serde::Value::Mapping(entry_map) = entry {
                                    for (entry_key, entry_value) in entry_map {
                                        let is_img_url = matches!(
                                            entry_key,
                                            yaml_serde::Value::String(k) if k == "imgUrl"
                                        );
                                        if !is_img_url {
                                            collect_non_history_media_refs_in_home_yaml(
                                                entry_value,
                                                refs,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        continue;
                    }
                }
                collect_non_history_media_refs_in_home_yaml(value, refs);
            }
        }
        _ => {}
    }
}

fn collect_cv_refs_in_yaml(value: &yaml_serde::Value, refs: &mut BTreeSet<String>) {
    if let yaml_serde::Value::Mapping(map) = value {
        for (key, value) in map {
            if let yaml_serde::Value::String(key_str) = key
                && key_str == "cvUrl"
                && let Some(path) = value.as_str().and_then(safe_relative_path)
            {
                refs.insert(path);
            }
        }
    }
}

fn section_thumbnail_file_name(section_prefix: &str, relative_path: &str, ext: &str) -> String {
    let digest = short_sha256_hex(&[relative_path.as_bytes()]);
    format!("{section_prefix}-40x40-{digest}.{ext}")
}

fn rewrite_section_img_urls_to_thumbnails(
    home_yaml: &mut yaml_serde::Value,
    content_media_root: &Path,
    bundle_media_root: &Path,
    section_key: &str,
    file_prefix: &str,
) -> Result<(), ContentDatabaseError> {
    let history_key = yaml_serde::Value::String(section_key.to_string());
    let img_url_key = yaml_serde::Value::String("imgUrl".to_string());

    let Some(root_map) = home_yaml.as_mapping_mut() else {
        return Ok(());
    };
    let Some(yaml_serde::Value::Sequence(entries)) = root_map.get_mut(&history_key) else {
        return Ok(());
    };

    for entry in entries {
        let yaml_serde::Value::Mapping(entry_map) = entry else {
            continue;
        };
        let Some(yaml_serde::Value::String(raw_url)) = entry_map.get_mut(&img_url_key) else {
            continue;
        };

        let Some(relative_path) = media_reference_to_relative_path(raw_url) else {
            continue;
        };

        let ext = Path::new(&relative_path)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .unwrap_or_default();

        let source_path = content_media_root.join(&relative_path);

        match ext.as_str() {
            "jpg" | "jpeg" | "png" | "webp" => {
                let file_name = section_thumbnail_file_name(file_prefix, &relative_path, &ext);
                let target_path = bundle_media_root.join(&file_name);
                write_thumbnail(&source_path, &target_path, 40)?;
                *raw_url = format!("media#{file_name}");
            }
            _ => {
                // Keep non-raster assets available for timeline entries.
                let target_path = bundle_media_root.join(&relative_path);
                copy_media_file(&source_path, &target_path)?;
            }
        }
    }

    Ok(())
}

fn replace_mermaid_blocks_in_nodes<F>(
    nodes: &mut [MarkdownNode],
    entry_handle: &str,
    bundle_mermaid_root: &Path,
    render_mermaid: &F,
) -> Result<(), ContentDatabaseError>
where
    F: Fn(&str, &Path) -> Result<(), ContentDatabaseError>,
{
    for node in nodes {
        if node.kind == "code_block"
            && node.attrs.get("language").map(String::as_str) == Some("mermaid")
        {
            let source = node_text(node);
            let digest = short_sha256_hex(&[entry_handle.as_bytes(), b"::", source.as_bytes()]);
            let file_name = format!("{}-{digest}.svg", entry_handle.replace('/', "-"));
            let svg_path = bundle_mermaid_root.join(&file_name);

            render_mermaid(&source, &svg_path)?;

            node.kind = "image".to_string();
            node.text.clear();
            node.children.clear();
            node.attrs.clear();
            node.attrs
                .insert("url".to_string(), public_mermaid_url(&file_name));
            node.attrs
                .insert("alt".to_string(), "Mermaid diagram".to_string());
            continue;
        }

        replace_mermaid_blocks_in_nodes(
            &mut node.children,
            entry_handle,
            bundle_mermaid_root,
            render_mermaid,
        )?;
    }

    Ok(())
}

fn render_mermaid_with_renderer(
    source: &str,
    output_path: &Path,
) -> Result<(), ContentDatabaseError> {
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|source| ContentDatabaseError::CreateDir {
            path: parent.display().to_string(),
            source,
        })?;
    }
    // Dark cyberpunk theme matching the site palette:
    // background ~oklch(0.07) ≈ #120909, primary neon-red ~oklch(0.65 0.26 25) ≈ #DC2626,
    // foreground ~oklch(0.93) ≈ #EDE8E8, accent copper ~oklch(0.72 0.14 52) ≈ #C07828.
    let theme = Theme {
        background: "transparent".to_string(),
        font_family: "'trebuchet ms', verdana, arial, sans-serif".to_string(),
        font_size: 16.0,
        primary_color: "#1A0B0B".to_string(),
        primary_text_color: "#EDE8E8".to_string(),
        primary_border_color: "#DC2626".to_string(),
        line_color: "#B91C1C".to_string(),
        secondary_color: "#130808".to_string(),
        tertiary_color: "#1A0B0B".to_string(),
        edge_label_background: "#0F0808".to_string(),
        cluster_background: "#130808".to_string(),
        cluster_border: "#7F1D1D".to_string(),
        text_color: "#EDE8E8".to_string(),
        sequence_actor_fill: "#1A0B0B".to_string(),
        sequence_actor_border: "#DC2626".to_string(),
        sequence_actor_line: "#846868".to_string(),
        sequence_note_fill: "#1A0F00".to_string(),
        sequence_note_border: "#C07828".to_string(),
        sequence_activation_fill: "#130808".to_string(),
        sequence_activation_border: "#7F1D1D".to_string(),
        pie_title_text_color: "#EDE8E8".to_string(),
        pie_section_text_color: "#EDE8E8".to_string(),
        pie_legend_text_color: "#EDE8E8".to_string(),
        pie_stroke_color: "#DC2626".to_string(),
        pie_outer_stroke_color: "#7F1D1D".to_string(),
        ..Theme::modern()
    };
    let mut layout = LayoutConfig {
        node_spacing: 112.0,
        rank_spacing: 144.0,
        max_label_width_chars: 36,
        ..LayoutConfig::default()
    };
    layout.flowchart.auto_spacing.enabled = false;

    let opts = RenderOptions { theme, layout };

    let svg =
        render_mermaid_svg(source, opts).map_err(|error| ContentDatabaseError::MermaidRender {
            path: output_path.display().to_string(),
            message: error.to_string(),
        })?;

    fs::write(output_path, svg).map_err(|source| ContentDatabaseError::WriteFile {
        path: output_path.display().to_string(),
        source,
    })?;

    Ok(())
}

pub(crate) fn process_mermaid_codeblocks_for_bundle_with<F>(
    bundle: &ContentOutputBundle,
    database: &mut ContentDatabase,
    render_mermaid: F,
) -> Result<(), ContentDatabaseError>
where
    F: Fn(&str, &Path) -> Result<(), ContentDatabaseError>,
{
    let bundle_mermaid_root = bundle.public_dir.join("mermaid");
    fs::create_dir_all(&bundle_mermaid_root).map_err(|source| ContentDatabaseError::CreateDir {
        path: bundle_mermaid_root.display().to_string(),
        source,
    })?;

    // Drafts get no public SVG: its file name would reveal the draft's handle.
    for entry in database
        .entries
        .iter_mut()
        .filter(|entry| entry.is_visible())
    {
        replace_mermaid_blocks_in_nodes(
            &mut entry.content.nodes,
            &entry.handle,
            &bundle_mermaid_root,
            &render_mermaid,
        )?;
        for translation in &mut entry.translations {
            replace_mermaid_blocks_in_nodes(
                &mut translation.content.nodes,
                &entry.handle,
                &bundle_mermaid_root,
                &render_mermaid,
            )?;
        }
    }

    Ok(())
}

pub fn process_mermaid_codeblocks_for_bundle(
    bundle: &ContentOutputBundle,
    database: &mut ContentDatabase,
) -> Result<(), ContentDatabaseError> {
    process_mermaid_codeblocks_for_bundle_with(bundle, database, render_mermaid_with_renderer)
}

pub fn process_markdown_media_for_bundle(
    content_root: impl AsRef<Path>,
    bundle: &ContentOutputBundle,
    database: &mut ContentDatabase,
) -> Result<(), ContentDatabaseError> {
    let content_media_root = content_root.as_ref().join("media");
    let bundle_media_root = bundle.public_dir.join("media");

    fs::create_dir_all(&bundle_media_root).map_err(|source| ContentDatabaseError::CreateDir {
        path: bundle_media_root.display().to_string(),
        source,
    })?;

    for entry in database
        .entries
        .iter_mut()
        .filter(|entry| entry.is_visible())
    {
        rewrite_media_urls_in_nodes(
            &mut entry.content.nodes,
            &content_media_root,
            &bundle_media_root,
        )?;
        for translation in &mut entry.translations {
            rewrite_media_urls_in_nodes(
                &mut translation.content.nodes,
                &content_media_root,
                &bundle_media_root,
            )?;
        }

        if let Some(relative_path) = media_reference_to_relative_path(&entry.image) {
            let src = content_media_root.join(&relative_path);
            let dst = bundle_media_root.join(&relative_path);
            copy_media_file(&src, &dst)?;
            entry.image = public_media_url(&relative_path);
        }
    }

    for item in &mut database.blog_timeline {
        if let Some(relative_path) = media_reference_to_relative_path(&item.image) {
            item.image = public_media_url(&relative_path);
        }
    }

    Ok(())
}

pub fn process_home_yaml_media_for_bundle(
    content_root: impl AsRef<Path>,
    bundle: &ContentOutputBundle,
) -> Result<(), ContentDatabaseError> {
    let content_media_root = content_root.as_ref().join("media");
    let bundle_media_root = bundle.public_dir.join("media");

    fs::create_dir_all(&bundle_media_root).map_err(|source| ContentDatabaseError::CreateDir {
        path: bundle_media_root.display().to_string(),
        source,
    })?;

    let home_src = content_root.as_ref().join("home.yaml");
    let home_content =
        fs::read_to_string(&home_src).map_err(|source| ContentDatabaseError::ReadFile {
            path: home_src.display().to_string(),
            source,
        })?;

    let mut home_yaml: yaml_serde::Value =
        yaml_serde::from_str(&home_content).map_err(|error| ContentDatabaseError::ParseYaml {
            path: home_src.display().to_string(),
            message: error.to_string(),
        })?;

    // Build 40x40 timeline icons and rewrite `history[].imgUrl` to these optimized assets.
    rewrite_section_img_urls_to_thumbnails(
        &mut home_yaml,
        &content_media_root,
        &bundle_media_root,
        "history",
        "timeline",
    )?;

    // Build 40x40 useful-links icons and rewrite `usefulLinks[].imgUrl` to optimized assets.
    rewrite_section_img_urls_to_thumbnails(
        &mut home_yaml,
        &content_media_root,
        &bundle_media_root,
        "usefulLinks",
        "useful-links",
    )?;

    let mut refs = BTreeSet::new();
    collect_non_history_media_refs_in_home_yaml(&home_yaml, &mut refs);
    collect_cv_refs_in_yaml(&home_yaml, &mut refs);

    for relative_path in refs {
        copy_media_file(
            &content_media_root.join(&relative_path),
            &bundle_media_root.join(&relative_path),
        )?;
    }

    let rewritten =
        yaml_serde::to_string(&home_yaml).map_err(|error| ContentDatabaseError::ParseYaml {
            path: bundle.home_path.display().to_string(),
            message: error.to_string(),
        })?;

    write_file_atomically(&bundle.home_path, rewritten)
}

fn create_parent_dir(path: &Path) -> Result<(), ContentDatabaseError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| ContentDatabaseError::CreateDir {
            path: parent.display().to_string(),
            source,
        })?;
    }
    Ok(())
}

/// Ship media byte for byte: re-encoding without a resize only loses quality or grows the file.
fn copy_media_file(src: &Path, dst: &Path) -> Result<(), ContentDatabaseError> {
    create_parent_dir(dst)?;
    copy_file_to_bundle(src, dst)
}

/// Downscale a jpg/png/webp to fit in `max_size` x `max_size`.
fn write_thumbnail(src: &Path, dst: &Path, max_size: u32) -> Result<(), ContentDatabaseError> {
    create_parent_dir(dst)?;
    let decode_error = |message: String| ContentDatabaseError::DecodeImage {
        path: src.display().to_string(),
        message,
    };
    let encode_error = |message: String| ContentDatabaseError::EncodeImage {
        path: dst.display().to_string(),
        message,
    };
    let image = ImageReader::open(src)
        .map_err(|error| decode_error(error.to_string()))?
        .decode()
        .map_err(|error| decode_error(error.to_string()))?
        .thumbnail(max_size, max_size);

    let is_jpeg = dst
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("jpg") || ext.eq_ignore_ascii_case("jpeg"));
    if !is_jpeg {
        return image
            .save(dst)
            .map_err(|error| encode_error(error.to_string()));
    }
    let mut file = fs::File::create(dst).map_err(|source| ContentDatabaseError::WriteFile {
        path: dst.display().to_string(),
        source,
    })?;
    JpegEncoder::new_with_quality(&mut file, 80)
        .encode_image(&image)
        .map_err(|error| encode_error(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::render_mermaid_with_renderer;

    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_directory() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time should be valid")
            .as_nanos();
        std::env::temp_dir().join(format!("content-assets-test-{nanos}"))
    }

    #[test]
    fn rendered_mermaid_svg_uses_renderer_aligned_text_metrics() {
        let output = temporary_directory();
        let svg_path = output.join("diagram.svg");

        render_mermaid_with_renderer(
            "flowchart TD; A[Create a Pull Request] --> B{Test Start}; B --> C[Test by Github Actions]; B --> D[Test flow by Tekton];",
            &svg_path,
        )
        .expect("render mermaid");

        let svg = fs::read_to_string(&svg_path).expect("read rendered svg");
        assert!(
            svg.contains("font-size=\"16\""),
            "svg should use larger text"
        );
        assert!(
            svg.contains("font-family=\"trebuchet ms,verdana,arial,sans-serif\""),
            "svg should use the renderer-calibrated font stack"
        );
        assert!(
            !svg.contains("aspect-ratio:"),
            "svg should keep natural geometry so edge origins stay aligned"
        );

        fs::remove_dir_all(output).expect("cleanup should succeed");
    }
}
