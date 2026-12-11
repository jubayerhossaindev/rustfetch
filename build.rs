use std::collections::{BTreeSet, HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn visit(directory: &Path, root: &Path, files: &mut Vec<(String, PathBuf)>) {
    for entry in fs::read_dir(directory).expect("read logo directory") {
        let entry = entry.expect("read logo directory entry");
        let path = entry.path();
        let kind = entry.file_type().expect("read logo entry type");
        if kind.is_dir() {
            visit(&path, root, files);
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "txt") {
            let relative = path.strip_prefix(root).expect("logo outside source directory")
                .to_string_lossy().replace('\\', "/");
            files.push((relative, path));
        }
    }
}

fn ascii_replacement(ch: char) -> &'static str {
    match ch {
        'À'|'Á'|'Â'|'Ã'|'Ä'|'Å'|'à'|'á'|'â'|'ã'|'ä'|'å' => "a",
        'Æ'|'æ' => "ae",
        'Ç'|'ç' => "c",
        'È'|'É'|'Ê'|'Ë'|'è'|'é'|'ê'|'ë' => "e",
        'Ì'|'Í'|'Î'|'Ï'|'ì'|'í'|'î'|'ï' => "i",
        'Ñ'|'ñ' => "n",
        'Ò'|'Ó'|'Ô'|'Õ'|'Ö'|'Ø'|'ò'|'ó'|'ô'|'õ'|'ö'|'ø' => "o",
        'Ù'|'Ú'|'Û'|'Ü'|'ù'|'ú'|'û'|'ü' => "u",
        'Ý'|'ý'|'ÿ' => "y",
        'ß' => "ss",
        'Ł'|'ł' => "l",
        'Œ'|'œ' => "oe",
        '█'|'▉'|'▊'|'▋'|'▌'|'▍'|'▎'|'▏'|'▐'|'▕'|
        '▖'|'▗'|'▘'|'▙'|'▚'|'▛'|'▜'|'▝'|'▞'|'▟'|
        '▀'|'▄'|'▔'|'▁'|'▂'|'▃'|'▅'|'▆'|'▇' => "#",
        '░'|'▒'|'▓' => "+",
        '─'|'━'|'┄'|'┅'|'┈'|'┉'|'╌'|'╍'|'═' => "-",
        '│'|'┃'|'┆'|'┇'|'┊'|'┋'|'╎'|'╏'|'║' => "|",
        '┌'|'┐'|'└'|'┘'|'├'|'┤'|'┬'|'┴'|'┼'|
        '╭'|'╮'|'╰'|'╯'|'╔'|'╗'|'╚'|'╝'|'╠'|'╣'|'╦'|'╩'|'╬' => "+",
        '•'|'●'|'◉'|'○'|'◦' => "o",
        '◆'|'◇'|'◈' => "*",
        '→'|'➜'|'➤' => ">",
        '←'|'⬅' => "<",
        '↑'|'⬆' => "^",
        '↓'|'⬇' => "v",
        '×'|'✕'|'✖' => "x",
        '✓'|'✔' => "+",
        _ => "#",
    }
}

fn ascii_safe(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch.is_ascii() {
            if ch == '\r' {
                continue;
            }
            if ch == '\t' {
                output.push(' ');
            } else if ch.is_ascii_control() && ch != '\n' {
                continue;
            } else {
                output.push(ch);
            }
        } else {
            output.push_str(ascii_replacement(ch));
        }
    }
    output
}

fn read_palettes(path: &Path) -> HashMap<String, [String; 9]> {
    let source = fs::read_to_string(path).expect("read logo palettes");
    let mut result = HashMap::new();
    for (line_number, line) in source.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') { continue; }
        let (name, colors) = line.split_once('\t')
            .unwrap_or_else(|| panic!("invalid palette row {}", line_number + 1));
        let values: Vec<String> = colors.split(',').map(str::to_owned).collect();
        let palette: [String; 9] = values.try_into()
            .unwrap_or_else(|_| panic!("palette row {} must have exactly nine colors", line_number + 1));
        assert!(result.insert(name.to_owned(), palette).is_none(), "duplicate palette key: {name}");
    }
    result
}

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    let asset_root = root.join("src/logo/ascii");
    let builtin_path = root.join("src/logo/builtin.rs");
    let palette_path = root.join("src/logo/palettes.tsv");
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));

    println!("cargo:rerun-if-changed={}", builtin_path.display());
    println!("cargo:rerun-if-changed={}", palette_path.display());

    let builtin = fs::read_to_string(&builtin_path).expect("read builtin catalogue");
    let mut curated = BTreeSet::new();
    for line in builtin.lines() {
        if let Some(marker) = line.find("\"/logos/") {
            let start = marker + 8;
            if let Some(end) = line[start..].find("\")") {
                curated.insert(line[start..start + end].to_owned());
            }
        }
    }
    assert_eq!(curated.len(), 57, "expected exactly 57 curated artwork references");

    let mut files = Vec::new();
    visit(&asset_root, &asset_root, &mut files);
    files.sort_by(|left, right| left.0.cmp(&right.0));
    assert_eq!(files.len(), 534, "source logo directory must contain exactly 534 .txt assets");

    let palettes = read_palettes(&palette_path);
    assert_eq!(palettes.len(), 534, "palette table must cover all 534 assets");

    let mut names = HashSet::new();
    let mut generated = String::new();
    let mut generated_count = 0usize;
    let mut artwork_fingerprints = HashSet::new();

    for (relative, source_path) in &files {
        println!("cargo:rerun-if-changed={}", source_path.display());
        let name = Path::new(relative).file_stem().and_then(|value| value.to_str())
            .expect("logo filename must be UTF-8");
        assert!(names.insert(name.to_owned()), "duplicate canonical filename: {name}");

        let raw = fs::read_to_string(source_path).expect("read logo artwork");
        let safe = ascii_safe(&raw);
        assert!(!safe.trim().is_empty(), "empty logo: {relative}");
        assert!(safe.is_ascii(), "ASCII conversion failed: {relative}");
        assert!(artwork_fingerprints.insert(safe.clone()), "duplicate ASCII artwork after sanitizing: {relative}");

        let output_path = out_dir.join("logos").join(relative);
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent).expect("create embedded artwork directory");
        }
        fs::write(&output_path, safe).expect("write ASCII-safe embedded artwork");

        if curated.contains(relative) { continue; }
        let palette = palettes.get(name).unwrap_or_else(|| panic!("missing logo palette: {name}"));
        let palette_source = palette.iter().map(|color| format!("{color:?}"))
            .collect::<Vec<_>>().join(", ");
        generated.push_str(&format!(
            "    BuiltinLogo {{ name: {name:?}, aliases: &[], art: include_str!(concat!(env!(\"OUT_DIR\"), \"/logos/{relative}\")), palette: [{palette_source}] }},\n"
        ));
        generated_count += 1;
    }

    assert_eq!(names.len(), 534, "canonical logo names must be unique");
    assert_eq!(generated_count, 477, "expected 477 generated logos plus 57 curated logos");
    let mut missing_curated = curated.clone();
    for (relative, _) in &files { missing_curated.remove(relative); }
    assert!(missing_curated.is_empty(), "curated references missing from source tree: {missing_curated:?}");

    fs::write(out_dir.join("generated_logos.rs"), generated)
        .expect("write generated builtin logo entries");
}
