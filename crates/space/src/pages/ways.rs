//! The ways to get space back, each as a line that leads to its page.

use crate::{
    app::{Msg, Page},
    scan::{Report, Thing},
};
use hale_apps_common::{count, frame::signed};
use hale_ui::{Hue, Words, lang::bytes, prelude::*};

/// The groups that have something in them.
pub(super) fn ways(r: &Report) -> Vec<Node<Msg>> {
    let sum = |all: &[Thing]| bytes(all.iter().map(|t| t.room).sum());
    let mut all = Vec::new();
    let mut add = |id, sign, n: usize, title, detail, size: Words, page| {
        if n > 0 {
            all.push(signed(id, sign, title, detail, size, Some(Msg::Go(page))));
        }
    };
    let files = |n| count(n, "dosya", "file", "files");
    add(
        "films",
        (Icon::Film, Hue::Red),
        r.films.len(),
        t("Filmler ve videolar", "Films and videos"),
        files(r.films.len()),
        sum(&r.films),
        Page::Films,
    );
    add(
        "large",
        (Icon::Document, Hue::Orange),
        r.large.len(),
        t("Diğer büyük dosyalar", "Other large files"),
        files(r.large.len()),
        sum(&r.large),
        Page::Large,
    );
    let quiet = t("Üç aydan uzun süredir dokunulmamış", "Not touched for more than three months");
    add(
        "still",
        (Icon::Clock, Hue::Grey),
        r.still.len(),
        t("Eski indirilenler", "Old downloads"),
        quiet,
        sum(&r.still),
        Page::Still,
    );
    let copies: u64 = r.copies.iter().map(crate::copies::Copies::room).sum();
    let once = t("Her birinden bir tane kalır", "One of each stays");
    add(
        "copies",
        (Icon::Grid, Hue::Purple),
        r.copies.len(),
        t("Aynı dosyanın kopyaları", "Copies of the same file"),
        once,
        bytes(copies),
        Page::Copies,
    );
    let left = count(r.left.len(), "uygulama", "app", "apps");
    add(
        "left",
        (Icon::Folder, Hue::Yellow),
        r.left.len(),
        t("Kaldırılan uygulamalardan kalanlar", "Left over from removed apps"),
        left,
        sum(&r.left),
        Page::Left,
    );
    let thrown = count(r.thrown, "öğe", "item", "items");
    add(
        "trash",
        (Icon::Trash, Hue::Teal),
        r.thrown,
        t("Çöp kutusu", "Trash"),
        thrown,
        bytes(r.sizes.trash),
        Page::Trash,
    );
    all
}
