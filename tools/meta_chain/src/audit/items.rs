use super::ToolResult;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub(super) fn item_tokens(source: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = source;
    while let Some(index) = rest.find("kubejs:") {
        rest = &rest[index..];
        let token = rest
            .split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':')))
            .next()
            .unwrap_or_default();
        if token.len() > "kubejs:".len() {
            found.insert(token.to_owned());
        }
        rest = &rest["kubejs:".len().min(rest.len())..];
    }
    found
}

pub(super) fn registered_items(source: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = source;
    while let Some(index) = rest.find("event.create('") {
        rest = &rest[index + "event.create('".len()..];
        if let Some(end) = rest.find('\'') {
            found.insert(format!("kubejs:{}", &rest[..end]));
            rest = &rest[end + 1..];
        } else {
            break;
        }
    }
    found
}

pub(super) fn normalize_item(value: &str) -> &str {
    let value = value.trim();
    if let Some((count, item)) = value.split_once('x') {
        if count.trim().parse::<u32>().is_ok() {
            return item.trim();
        }
    }
    value
}

pub(super) fn check_custom_item_localization(
    repo_root: &Path,
    registry: &BTreeSet<String>,
) -> ToolResult<()> {
    let language: serde_json::Value = serde_json::from_str(&fs::read_to_string(
        repo_root.join("kubejs/assets/kubejs/lang/en_us.json"),
    )?)?;
    let tooltip = fs::read_to_string(repo_root.join("kubejs/client_scripts/ui_tooltips.js"))?;
    for item in registry {
        let key = format!("item.{}", item.replace(':', "."));
        if language
            .get(&key)
            .and_then(|value| value.as_str())
            .is_none()
        {
            return Err(
                format!("{item}: registered custom item is missing {key} in en_us.json").into(),
            );
        }
        if !tooltip.contains(item) {
            return Err(
                format!("{item}: registered custom item is missing tooltip coverage").into(),
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{check_custom_item_localization, item_tokens, normalize_item, registered_items};
    use crate::audit::test_support::{repo_root, temp_dir};
    use std::collections::BTreeSet;
    use std::fs;

    #[test]
    fn item_tokens_extracts_valid_tokens_and_ignores_bare_prefix() {
        let source =
            "const a = 'kubejs:city_coin'; const b = 'kubejs:'; // kubejs:sub-item.v1, kubejs:foo";
        let tokens = item_tokens(source);
        assert!(tokens.contains("kubejs:city_coin"));
        assert!(tokens.contains("kubejs:sub-item.v1"));
        assert!(tokens.contains("kubejs:foo"));
        assert!(!tokens.contains("kubejs:"));
        assert_eq!(tokens.len(), 3);
    }

    #[test]
    fn registered_items_handles_unterminated_quote_without_panicking() {
        let source = "event.create('brass_permit'); event.create('unterminated";
        let items = registered_items(source);
        assert_eq!(
            items,
            BTreeSet::from(["kubejs:brass_permit".to_owned()])
        );
    }

    #[test]
    fn normalize_item_strips_numeric_count_prefix_only() {
        assert_eq!(
            normalize_item(" 64x minecraft:raw_iron "),
            "minecraft:raw_iron"
        );
        assert_eq!(
            normalize_item("kubejs:sealed_ore_crate"),
            "kubejs:sealed_ore_crate"
        );
        assert_eq!(normalize_item("12 x create:track"), "create:track");
        assert_eq!(normalize_item("0x minecraft:stick"), "minecraft:stick");
        assert_eq!(normalize_item("box:item"), "box:item");
    }

    #[test]
    fn custom_item_localization_rejects_missing_lang_or_tooltip_entry() {
        let root = temp_dir("bureaucracy_item_loc_test");
        let lang_dir = root.join("kubejs/assets/kubejs/lang");
        let client_dir = root.join("kubejs/client_scripts");
        fs::create_dir_all(&lang_dir).unwrap();
        fs::create_dir_all(&client_dir).unwrap();

        let registry = BTreeSet::from(["kubejs:test_permit".to_owned()]);
        fs::write(
            lang_dir.join("en_us.json"),
            r#"{"item.kubejs.test_permit":"Test Permit"}"#,
        )
        .unwrap();
        fs::write(client_dir.join("ui_tooltips.js"), "kubejs:test_permit").unwrap();
        assert!(check_custom_item_localization(&root, &registry).is_ok());

        fs::write(client_dir.join("ui_tooltips.js"), "// empty").unwrap();
        assert!(check_custom_item_localization(&root, &registry).is_err());

        fs::write(lang_dir.join("en_us.json"), "{}").unwrap();
        fs::write(client_dir.join("ui_tooltips.js"), "kubejs:test_permit").unwrap();
        assert!(check_custom_item_localization(&root, &registry).is_err());

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn repository_custom_items_have_localization_and_tooltips() {
        let startup = fs::read_to_string(
            repo_root().join("kubejs/startup_scripts/01_custom_items.js"),
        )
        .unwrap();
        let registry = registered_items(&startup);
        assert!(!registry.is_empty());
        assert!(check_custom_item_localization(repo_root(), &registry).is_ok());
    }
}
