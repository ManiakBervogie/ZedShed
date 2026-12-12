use text::Rope;

const MAX_SCAN_BYTES: usize = 16 * 1024;

pub(crate) fn detect_language_from_rope(rope: &Rope, max_lines: usize) -> Option<&'static str> {
    if max_lines == 0 || rope.is_empty() {
        return None;
    }

    let scan_len = rope.len().min(MAX_SCAN_BYTES);
    let mut buf = String::with_capacity(scan_len);
    for chunk in rope.chunks_in_range(0..scan_len) {
        buf.push_str(chunk);
    }

    detect_language_from_content(&buf, max_lines)
}

pub fn detect_language_from_content(content: &str, max_lines: usize) -> Option<&'static str> {
    if max_lines == 0 {
        return None;
    }

    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut non_empty_seen = 0;
    let mut json_candidate = false;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        if non_empty_seen == 0 {
            if let Some(lang) = match_first_line(line) {
                return Some(lang);
            }
            if line == "{" || line == "[" {
                json_candidate = true;
            }
        } else if json_candidate {
            if looks_like_json_continuation(line) {
                return Some("JSON");
            }
            json_candidate = false;
        }

        if let Some(lang) = match_any_header_line(line) {
            return Some(lang);
        }

        non_empty_seen += 1;
        if non_empty_seen >= max_lines {
            break;
        }
    }

    None
}

fn match_first_line(line: &str) -> Option<&'static str> {
    if line.starts_with("<?xml") {
        return Some("XML");
    }

    if starts_with_ignore_ascii_case(line, "<!doctype html")
        || starts_with_ignore_ascii_case(line, "<html")
    {
        return Some("HTML");
    }

    if line.starts_with("// ==UserScript==") {
        return Some("JavaScript");
    }

    None
}

fn match_any_header_line(line: &str) -> Option<&'static str> {
    if starts_with_ignore_ascii_case(line, "@echo off")
        || starts_with_ignore_ascii_case(line, "@echo on")
        || starts_with_ignore_ascii_case(line, "setlocal")
        || starts_with_ignore_ascii_case(line, "rem ")
    {
        return Some("Batch");
    }

    if line.contains("$env:")
        || starts_with_ignore_ascii_case(line, "param(")
        || starts_with_ignore_ascii_case(line, "param (")
        || has_powershell_cmdlet(line)
    {
        return Some("PowerShell");
    }

    if (line.starts_with("from ") && line.contains(" import "))
        || (line.starts_with("def ") && line.ends_with(':'))
        || (line.starts_with("class ") && line.ends_with(':'))
    {
        return Some("Python");
    }

    if line.starts_with("set -e")
        || line.starts_with("set -u")
        || line.starts_with("set -o pipefail")
        || (line.starts_with("export ") && line.contains('='))
    {
        return Some("Shell Script");
    }

    if line.starts_with("// ==UserScript==")
        || (line.starts_with("import ") && line.contains(" from "))
        || line.starts_with("'use strict';")
        || line.starts_with("\"use strict\";")
    {
        return Some("JavaScript");
    }

    None
}

fn looks_like_json_continuation(line: &str) -> bool {
    (line.starts_with('"') && line.contains("\":"))
        || line.starts_with('{')
        || line.starts_with('[')
        || line == "}"
        || line == "]"
}

fn starts_with_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    haystack
        .get(..needle.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(needle))
}

fn has_powershell_cmdlet(line: &str) -> bool {
    const VERBS: &[&str] = &[
        "Get-", "Set-", "New-", "Remove-", "Invoke-", "Write-", "Start-", "Stop-", "Test-",
    ];

    let token = line.split_whitespace().next().unwrap_or("");
    VERBS
        .iter()
        .any(|verb| starts_with_ignore_ascii_case(token, verb) && token.len() > verb.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_and_disabled() {
        assert_eq!(detect_language_from_content("", 3), None);
        assert_eq!(detect_language_from_content("   \n\t\r\n  ", 3), None);
        assert_eq!(detect_language_from_content("<?xml version=\"1.0\"?>", 0), None);
    }

    #[test]
    fn test_bom_and_leading_whitespace() {
        let content = "\u{feff}\n\n   <?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<root/>";
        assert_eq!(detect_language_from_content(content, 3), Some("XML"));
    }

    #[test]
    fn test_line_limit_enforcement() {
        let content = "line one\nline two\nline three\n@echo off\n";
        assert_eq!(detect_language_from_content(content, 3), None);
        assert_eq!(detect_language_from_content(content, 4), Some("Batch"));
    }

    #[test]
    fn test_userscript_and_js() {
        let userscript = "// ==UserScript==\n// @name Test\n// ==/UserScript==\n";
        assert_eq!(detect_language_from_content(userscript, 3), Some("JavaScript"));

        let esm = "\n'use strict';\nimport { foo } from './bar.js';\n";
        assert_eq!(detect_language_from_content(esm, 3), Some("JavaScript"));
    }

    #[test]
    fn test_windows_batch() {
        assert_eq!(
            detect_language_from_content("@ECHO OFF\nsetlocal enabledelayedexpansion", 3),
            Some("Batch")
        );
        assert_eq!(
            detect_language_from_content("REM Build script\nsetlocal", 3),
            Some("Batch")
        );
    }

    #[test]
    fn test_powershell() {
        assert_eq!(
            detect_language_from_content("$env:PATH += ';C:\\bin'\nGet-ChildItem", 3),
            Some("PowerShell")
        );
        assert_eq!(
            detect_language_from_content("param(\n    [string]$Name\n)", 3),
            Some("PowerShell")
        );
        assert_eq!(
            detect_language_from_content("Invoke-WebRequest -Uri https://example.com", 3),
            Some("PowerShell")
        );
    }

    #[test]
    fn test_markup_and_json() {
        assert_eq!(
            detect_language_from_content("<!DOCTYPE html>\n<html>", 3),
            Some("HTML")
        );
        assert_eq!(
            detect_language_from_content("{\n  \"version\": 1\n}", 3),
            Some("JSON")
        );
        assert_eq!(
            detect_language_from_content("{\n  not valid json\n}", 3),
            None
        );
    }

    #[test]
    fn test_python_and_shell() {
        assert_eq!(
            detect_language_from_content("from pathlib import Path\n\ndef main():", 3),
            Some("Python")
        );
        assert_eq!(
            detect_language_from_content("set -euo pipefail\nexport FOO=bar", 3),
            Some("Shell Script")
        );
    }

    #[test]
    fn test_rope_detection() {
        let rope = Rope::from("\u{feff}\n@echo off\necho hello\n");
        assert_eq!(detect_language_from_rope(&rope, 3), Some("Batch"));
    }
}