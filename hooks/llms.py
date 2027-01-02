"""Gera llms.txt e llms-full.txt no build do MkDocs."""

import re
from pathlib import Path


def _summary(path: Path, fallback: str) -> str:
    if not path.is_file():
        return fallback
    in_code = False
    for line in path.read_text(encoding="utf-8").splitlines():
        text = line.strip()
        if text.startswith("```"):
            in_code = not in_code
            continue
        if in_code or not text:
            continue
        if text[0] in "#<|>-*!" or text.startswith("---"):
            continue
        text = re.sub(r"!\[[^\]]*\]\([^)]*\)", "", text)
        text = re.sub(r"\[([^\]]+)\]\([^)]*\)", r"\1", text)
        text = re.sub(r"[`*_~]", "", text)
        text = re.sub(r"\s+", " ", text).strip()
        if text:
            return text if len(text) <= 180 else text[:177].rstrip() + "..."
    return fallback


def _url(site_url: str, target: str, use_directory_urls: bool) -> str:
    if target.startswith(("http://", "https://", "mailto:")):
        return target
    if not use_directory_urls:
        return f"{site_url}{target}"
    if target == "index.md":
        return site_url
    if target.endswith("/index.md"):
        return f"{site_url}{target[:-len('index.md')]}"
    return f"{site_url}{target[:-3]}/"


def _entries(nav):
    for item in nav or []:
        if not isinstance(item, dict):
            continue
        for title, value in item.items():
            if isinstance(value, str):
                yield None, title, value
            elif isinstance(value, list):
                for sub in value:
                    if not isinstance(sub, dict):
                        continue
                    for sub_title, sub_value in sub.items():
                        if isinstance(sub_value, str):
                            yield title, sub_title, sub_value


def on_post_build(config):
    docs_dir = Path(config["docs_dir"])
    site_dir = Path(config["site_dir"])
    site_name = config["site_name"]
    site_description = config.get("site_description") or ""
    site_url = config["site_url"].rstrip("/") + "/"
    use_directory_urls = config.get("use_directory_urls", True)
    entries = list(_entries(config.get("nav")))

    index = [f"# {site_name}", "", f"> {site_description}", ""]
    index += [f"Documentação completa em um arquivo: {site_url}llms-full.txt", ""]

    current_section = object()
    for section, title, target in entries:
        heading = section or "Início"
        if heading != current_section:
            if index[-1]:
                index.append("")
            index += [f"## {heading}", ""]
            current_section = heading
        url = _url(site_url, target, use_directory_urls)
        if url == site_url:
            summary = site_description
        elif target.startswith(("http://", "https://")):
            summary = ""
        else:
            summary = _summary(docs_dir / target.split("#")[0], title)
        suffix = f": {summary}" if summary else ""
        index.append(f"- [{title}]({url}){suffix}")
    index.append("")

    parts = [f"# {site_name} - Full Documentation", ""]
    seen = set()
    for _section, _title, target in entries:
        target = target.split("#")[0]
        if target.startswith(("http://", "https://", "mailto:")) or target in seen:
            continue
        seen.add(target)
        path = docs_dir / target
        if not path.is_file():
            continue
        parts += [
            f"<!-- FILE: docs/{target} -->",
            path.read_text(encoding="utf-8").strip(),
            "",
            "---",
            "",
        ]

    (site_dir / "llms.txt").write_text("\n".join(index), encoding="utf-8")
    (site_dir / "llms-full.txt").write_text("\n".join(parts).rstrip() + "\n", encoding="utf-8")
