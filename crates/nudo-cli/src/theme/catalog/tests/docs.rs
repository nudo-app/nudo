//! The other two files the generator writes: `table.rs`, which lists the themes for `include_str!`,
//! and `THEMES-LICENSES.md`, with the notice each source's licence asks to keep.

use std::fmt::Write;

use super::theme_text::Entry;

/// `catalog/table.rs`.
pub(super) fn table(entries: &[Entry]) -> String {
    let mut out = String::from(
        "//! The themes of the catalog and their text, generated with them (see `tests/`).\n\n\
         #[rustfmt::skip]\n\
         pub(crate) const CATALOG: &[(&str, &str)] = &[\n",
    );
    for entry in entries {
        let _ = writeln!(
            out,
            "    (\"{name}\", include_str!(\"{name}.toml\")),",
            name = entry.name
        );
    }
    out.push_str("];\n");
    out
}

/// The body of the MIT licence, which every MIT source has word for word after its own
/// copyright line.
const MIT: &str = "\
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the \"Software\"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.";

/// The notice of the Apache License 2.0, as its appendix words it.
const APACHE: &str = "\
Licensed under the Apache License, Version 2.0 (the \"License\");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an \"AS IS\" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.";

/// The section of one source repository.
fn section(repo: &[&Entry]) -> String {
    let first = repo[0];
    let mut out = format!("## {}\n\n{} ({})\n\n", first.repo, first.holder, first.spdx);
    for entry in repo {
        let how = if entry.transcribed {
            "transcribed from"
        } else {
            "copied from"
        };
        let _ = writeln!(
            out,
            "- `{}`, {how} `{}` at commit `{}`",
            entry.name, entry.file, entry.commit
        );
    }
    let notice = if first.spdx == "Apache-2.0" {
        format!(
            "{}\n\n{APACHE}\n\nThe colours of these sheets are mapped onto nudo's theme keys \
             and some are mixed with the background for contrast: the generated themes are \
             modified from the originals.\n\nThe full text of the licence is in \
             LICENSE-APACHE-2.0, at the root of the repository.",
            first.holder
        )
    } else {
        format!("{}\n\n{MIT}", first.holder)
    };
    let _ = write!(out, "\n```text\n{notice}\n```\n");
    out
}

/// `THEMES-LICENSES.md`: one section per repository, in the order of the manifest.
pub(super) fn licences(entries: &[Entry]) -> String {
    let mut out = String::from(
        "# Theme licences\n\n\
         The themes embedded in nudo (`crates/nudo-cli/src/theme/catalog/`, ADR 0132) take their \
         colours from the sheets of the repositories below, each under its own licence, which \
         this file keeps. Generated with the themes: `UPDATE_THEMES=1 cargo test -p nudo-cli \
         catalog` rewrites it.\n",
    );
    let mut repos: Vec<&str> = Vec::new();
    for entry in entries {
        if !repos.contains(&entry.repo.as_str()) {
            repos.push(&entry.repo);
        }
    }
    for repo in repos {
        let of_repo: Vec<&Entry> = entries.iter().filter(|e| e.repo == repo).collect();
        out.push('\n');
        out.push_str(&section(&of_repo));
    }
    out
}
