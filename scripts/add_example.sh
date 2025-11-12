#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

next_example="$(python3 <<'PY'
import re
from pathlib import Path

crates = Path("crates")
crates.mkdir(exist_ok=True)
pattern = re.compile(r"example-(\d+)$")
ids = []
for entry in crates.iterdir():
    if entry.is_dir():
        match = pattern.fullmatch(entry.name)
        if match:
            ids.append(int(match.group(1)))

next_id = max(ids) + 1 if ids else 1
print(f"example-{next_id:02d}")
PY
)"

crate_dir="crates/${next_example}"
echo "Scaffolding ${crate_dir}"
mkdir -p "${crate_dir}/src"

cat <<EOF > "${crate_dir}/Cargo.toml"
[package]
name = "${next_example}"
version = "0.1.0"
edition = "2021"

[dependencies]
gpui.workspace = true
gpui-component.workspace = true
EOF

cat <<EOF > "${crate_dir}/src/main.rs"
use gpui::{
    div, prelude::*, px, size, App, Application, Bounds, Context, SharedString, Window,
    WindowBounds, WindowOptions,
};

struct ExampleView {
    label: SharedString,
}

impl Render for ExampleView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .text_xl()
            .child(format!("Hello from {}", self.label))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(320.), px(240.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| ExampleView {
                label: SharedString::from("${next_example}"),
            }),
        )
        .unwrap();
    });
}
EOF

EXAMPLE_DIR="${next_example}" python3 <<'PY'
import os
import tomllib
from pathlib import Path

example_dir = os.environ["EXAMPLE_DIR"]
path = Path("Cargo.toml")
data = tomllib.loads(path.read_text())
workspace = data.setdefault("workspace", {})
members = workspace.setdefault("members", [])
new_member = f"crates/{example_dir}"
if new_member not in members:
    members.append(new_member)
dependencies = workspace.get("dependencies", {})
resolver = workspace.get("resolver")

lines = ["[workspace]", "members = ["]
for member in members:
    lines.append(f'    "{member}",')
lines.append("]")
if resolver:
    lines.append("")
    lines.append(f'resolver = "{resolver}"')
lines.append("")
lines.append("[workspace.dependencies]")
for key, value in dependencies.items():
    lines.append(f'{key} = "{value}"')
lines.append("")

path.write_text("\n".join(lines))
PY

echo "Created ${crate_dir} and updated Cargo.toml"
