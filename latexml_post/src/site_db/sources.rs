//! Which document of a site xr's `\externaldocument{file}` names, by where the documents' sources are.

use std::path::Path;

use latexml_core::util::pathname;

use super::view::DocumentRows;

struct Source {
  /// Absolute; `None` where the source has no folder of its own (standard input, an archive).
  folder: Option<String>,
  stem:   String,
}

#[derive(Default)]
pub(super) struct Sources(Vec<Source>);

/// `file` read from `folder`.
fn within(folder: &str, file: &str) -> String {
  pathname::canonical(&Path::new(folder).join(file).to_string_lossy())
}

impl Sources {
  /// The database's folder is `beside`.
  pub(super) fn new(documents: &[DocumentRows], beside: &str) -> Self {
    let source = |document: &DocumentRows| Source {
      folder: document
        .origin
        .source_folder
        .as_ref()
        .map(|folder| within(beside, folder)),
      stem:   document.origin.source.clone(),
    };
    Sources(documents.iter().map(source).collect())
  }

  /// The document whose source, without its extension, is `file` as TeX reads it from the folder of `from`'s source
  /// (`\openin`, so the main file's whichever file declares it): `from` itself first, else the last. Where one of the
  /// two folders is not known, the only document with the name.
  pub(super) fn named(&self, file: &str, from: usize) -> Option<usize> {
    let own = self.0.get(from)?;
    if let Some(folder) = &own.folder {
      // (as the system opens it: links to folders followed, as the folders stored are)
      let file = pathname::resolved_directory_of(&Path::new(folder).join(file).to_string_lossy());
      let is_named = |source: &Source| {
        !source.stem.is_empty()
          && (source.folder.as_ref()).is_some_and(|folder| within(folder, &source.stem) == file)
      };
      if is_named(own) {
        return Some(from);
      }
      if let Some(found) = self.0.iter().rposition(is_named) {
        return Some(found);
      }
    }
    let stem = file.rsplit('/').next().filter(|stem| !stem.is_empty())?;
    let mut same = (0..self.0.len()).filter(|n| self.0[*n].stem == stem);
    let only = same.next().filter(|_| same.next().is_none())?;
    (own.folder.is_none() || self.0[only].folder.is_none()).then_some(only)
  }
}
