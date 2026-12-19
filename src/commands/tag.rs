use anyhow::Result;
use rusqlite::Connection;

use crate::db;
use crate::ui;

pub fn run(conn: &Connection, query: &str) -> Result<()> {
    let Some(doc) = ui::resolve(conn, query)? else {
        return Ok(());
    };

    let current = db::tags_for(conn, &doc.id)?;
    println!("{}\n", doc.title);

    let tags = ui::ask_tags(conn, &current, "")?;
    db::set_tags(conn, &doc.id, &tags)?;
    println!(
        "tags: {}",
        if tags.is_empty() {
            "(none)".to_string()
        } else {
            tags.join(", ")
        }
    );
    Ok(())
}

/// Tag several documents at once: pick them, then pick the tags to add (or,
/// with `remove`, the tags to take off). Tags the documents already carry are
/// left alone either way.
pub fn run_many(conn: &Connection, query: &str, untagged: bool, remove: bool) -> Result<()> {
    let mut docs = Vec::new();
    for doc in db::search(conn, query)? {
        if !untagged || db::tags_for(conn, &doc.id)?.is_empty() {
            docs.push(doc);
        }
    }
    if docs.is_empty() {
        println!("no documents to tag.");
        return Ok(());
    }

    // A query already says which documents are meant, so start with all of
    // them ticked; browsing the whole catalog starts with none.
    let chosen = ui::pick_many(docs, "documents", !query.trim().is_empty())?;
    if chosen.is_empty() {
        println!("nothing selected.");
        return Ok(());
    }

    if remove {
        let mut carried: Vec<String> = Vec::new();
        for doc in &chosen {
            for tag in db::tags_for(conn, &doc.id)? {
                if !carried.contains(&tag) {
                    carried.push(tag);
                }
            }
        }
        if carried.is_empty() {
            println!("the selected documents have no tags.");
            return Ok(());
        }
        carried.sort();

        let tags = ui::pick_tags(carried, "tags to remove")?;
        if tags.is_empty() {
            println!("no tags removed.");
            return Ok(());
        }
        for doc in &chosen {
            db::remove_tags(conn, &doc.id, &tags)?;
        }
        println!(
            "removed {} from {} document(s).",
            tags.join(", "),
            chosen.len()
        );
    } else {
        let tags = ui::ask_tags(conn, &[], "")?;
        if tags.is_empty() {
            println!("no tags added.");
            return Ok(());
        }
        for doc in &chosen {
            db::add_tags(conn, &doc.id, &tags)?;
        }
        println!("added {} to {} document(s).", tags.join(", "), chosen.len());
    }
    Ok(())
}
