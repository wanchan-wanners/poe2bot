//! /setup channel | showcase | found | remove-found | refresh-uniques | icons | account | ladder.
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash, \u{b7} middle dot.

use std::sync::Mutex;

use serenity::all::{ChannelId, CreateAutocompleteResponse};

use crate::catalog::CatalogError;
use crate::commands::{
    MAX_CHOICES, MAX_LABEL, Reply, autocomplete, clip, contains_ci, is_admin, name_fn, send,
};
use crate::db::{Database, Find};
use crate::state::{Context, Error, lock_db};

pub const ONLY_ADMINS: &str = "Only admins (Manage Server) can do that.";

/// What /setup refresh-uniques says. A data source problem is a message; other errors are raised.
pub fn refresh_message(result: Result<Option<usize>, Error>) -> Result<String, Error> {
    match result {
        Ok(count) => Ok(format!("Loaded {} uniques.", count.unwrap_or(0))),
        Err(e) if e.downcast_ref::<CatalogError>().is_some() => {
            Ok("Couldn't load the unique list \u{2014} kept the existing one.".to_string())
        }
        Err(e) => Err(e),
    }
}

pub fn icons_message(added: usize, problems: &[String]) -> String {
    if problems.is_empty() {
        format!("Done \u{2014} uploaded {added} new icon(s).")
    } else {
        problems.join("\n")
    }
}

/// Bot setup (admins only)
#[poise::command(
    slash_command,
    rename = "setup",
    subcommands(
        "setup_channel",
        "setup_showcase",
        "setup_found",
        "setup_remove_found",
        "setup_refresh_uniques",
        "setup_icons",
        "crate::commands::account::setup_account",
        "crate::commands::account::setup_ladder"
    ),
    subcommand_required,
    default_member_permissions = "MANAGE_GUILD"
)]
pub async fn setup(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Choose the channel where pasted items become showcases
#[poise::command(slash_command, rename = "showcase")]
pub async fn setup_showcase(
    ctx: Context<'_>,
    #[description = "Channel where players paste items to showcase them"]
    #[channel_types("Text", "News")]
    channel: ChannelId,
) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    crate::state::lock_db(&ctx.data().db).set_setting(
        crate::commands::showcase::CHANNEL_KEY,
        &channel.get().to_string(),
    )?;
    send(
        ctx,
        Reply::private(format!(
            "Items pasted in <#{}> now become showcases. The bot needs Manage Messages there \
             to tidy away the raw paste.",
            channel.get()
        )),
    )
    .await
}

/// Choose the channel where pasted uniques are logged as found
#[poise::command(slash_command, rename = "found")]
pub async fn setup_found(
    ctx: Context<'_>,
    #[description = "Channel where players paste uniques they found"]
    #[channel_types("Text", "News")]
    channel: ChannelId,
) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    crate::state::lock_db(&ctx.data().db).set_setting(
        crate::commands::showcase::FOUND_CHANNEL_KEY,
        &channel.get().to_string(),
    )?;
    send(
        ctx,
        Reply::private(format!(
            "Uniques pasted in <#{}> are now logged as found.",
            channel.get()
        )),
    )
    .await
}

/// What identifies a find in the /setup remove-found list.
fn find_id(f: &Find) -> String {
    match f.drop_id {
        Some(id) => format!("drop:{id}"),
        None => clip(
            &format!("found:{}:{}", f.owner_id, f.name.to_lowercase()),
            MAX_LABEL,
        ),
    }
}

/// Everyone's finds, newest first, as "unique, finder, when" choices.
pub fn remove_found_choices(
    db: &Mutex<Database>,
    current: &str,
    name_of: &dyn Fn(i64) -> String,
) -> Result<Vec<(String, String)>, Error> {
    let finds = lock_db(db).finds()?;
    Ok(finds
        .iter()
        .map(|f| {
            let when = f.at.get(..16).unwrap_or(&f.at).replace('T', " ");
            // Details first, so a very long name can't push them off the end.
            let tail = format!(" \u{b7} {} \u{b7} {when} UTC", name_of(f.owner_id));
            let room = MAX_LABEL.saturating_sub(tail.chars().count());
            let label = clip(&format!("{}{tail}", clip(&f.name, room)), MAX_LABEL);
            (label, find_id(f))
        })
        .filter(|(label, _)| contains_ci(label, current))
        .take(MAX_CHOICES)
        .collect())
}

pub fn handle_remove_found(
    db: &Mutex<Database>,
    entry: &str,
    name_of: &dyn Fn(i64) -> String,
) -> Result<Reply, Error> {
    let db = lock_db(db);
    let find = db.finds()?.into_iter().find(|f| find_id(f) == entry.trim());
    let Some(find) = find else {
        return Ok(Reply::private("Pick an entry from the list."));
    };
    db.remove_find(&find)?;
    let who = name_of(find.owner_id);
    let mut text = format!(
        "Removed **{}** (found by **{who}**) from Recently found. The website updates within a \
         minute. If it has a post in Discord, delete that by hand.",
        find.name
    );
    if find.drop_id.is_some() {
        return Ok(Reply::private(text));
    }
    let key = find.name.to_lowercase();
    if db
        .remaining_needs()?
        .iter()
        .any(|n| n.owner_id == find.owner_id && n.name.to_lowercase() == key)
    {
        text.push_str(&format!(" It's back on **{who}**'s wishlist."));
    }
    Ok(Reply::private(text).refreshing())
}

async fn remove_found_autocomplete(ctx: Context<'_>, current: &str) -> CreateAutocompleteResponse {
    if !is_admin(ctx) {
        return autocomplete(Vec::new());
    }
    let names = name_fn(ctx);
    let c = remove_found_choices(&ctx.data().db, current, &names).unwrap_or_else(|e| {
        tracing::error!("Autocomplete for /setup remove-found failed: {e}");
        Vec::new()
    });
    autocomplete(c)
}

/// Take an entry out of Recently found
#[poise::command(slash_command, rename = "remove-found")]
pub async fn setup_remove_found(
    ctx: Context<'_>,
    #[description = "The find to remove"]
    #[autocomplete = "remove_found_autocomplete"]
    entry: String,
) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    let reply = handle_remove_found(&ctx.data().db, &entry, &name_fn(ctx))?;
    send(ctx, reply).await
}

/// Choose the channel where the wishlist lives
#[poise::command(slash_command, rename = "channel")]
pub async fn setup_channel(
    ctx: Context<'_>,
    #[description = "Channel for the wishlist"]
    #[channel_types("Text", "News")]
    channel: ChannelId,
) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    ctx.defer_ephemeral().await?;
    ctx.data()
        .move_list(ctx.serenity_context(), channel.get())
        .await;
    send(
        ctx,
        Reply::private(format!("The wishlist now lives in <#{}>.", channel.get())),
    )
    .await
}

/// Reload the list of PoE2 uniques
#[poise::command(slash_command, rename = "refresh-uniques")]
pub async fn setup_refresh_uniques(ctx: Context<'_>) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    ctx.defer_ephemeral().await?;
    let result = ctx
        .data()
        .refresh_catalog(ctx.serenity_context(), true)
        .await;
    if let Err(e) = &result
        && e.downcast_ref::<CatalogError>().is_some()
    {
        tracing::warn!("/setup refresh-uniques: {e}");
    }
    send(ctx, Reply::private(refresh_message(result)?)).await
}

/// Upload the game icons for farming mechanics to the bot
#[poise::command(slash_command, rename = "icons")]
pub async fn setup_icons(ctx: Context<'_>) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    ctx.defer_ephemeral().await?;
    let (added, problems) = ctx
        .data()
        .sync_icons(ctx.serenity_context().http.clone())
        .await?;
    send(ctx, Reply::private(icons_message(added, &problems))).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{db, hh_count, name_of};
    use crate::db::FoundSource;

    #[test]
    fn remove_found_takes_out_only_the_picked_find() {
        let db = db();
        {
            let d = lock_db(&db);
            d.add_drop(7, "Headhunter").unwrap();
            d.add_drop(7, "Headhunter").unwrap();
            d.add_drop(8, "Heart of the Well").unwrap();
        }
        let all = remove_found_choices(&db, "", &name_of).unwrap();
        assert_eq!(all.len(), 3);
        let heart = remove_found_choices(&db, "heart", &name_of).unwrap();
        assert_eq!(heart.len(), 1);
        assert!(
            heart[0]
                .0
                .starts_with("Heart of the Well \u{b7} 8 \u{b7} 20")
        );

        let hh = remove_found_choices(&db, "headhunter", &name_of).unwrap();
        let reply = handle_remove_found(&db, &hh[0].1, &name_of).unwrap();
        assert!(
            reply
                .content
                .starts_with("Removed **Headhunter** (found by **7**)")
        );
        assert!(!reply.content.contains("wishlist") && !reply.content.contains("<@"));
        let left = remove_found_choices(&db, "", &name_of).unwrap();
        assert_eq!(left.len(), 2);
        assert!(left.contains(&hh[1]) && left.contains(&heart[0]));

        // Already gone, or typed instead of picked.
        for entry in [hh[0].1.as_str(), "Headhunter", ""] {
            let reply = handle_remove_found(&db, entry, &name_of).unwrap();
            assert_eq!(reply.content, "Pick an entry from the list.");
        }
        assert_eq!(lock_db(&db).finds().unwrap().len(), 2);
    }

    #[test]
    fn removing_a_wishlist_find_puts_it_back_for_that_player_only() {
        let db = db();
        {
            let d = lock_db(&db);
            for uid in [7, 8] {
                d.upsert_build(uid, "Main", "s", &[hh_count(2)], "", "")
                    .unwrap();
                d.mark_found(uid, "Headhunter", FoundSource::Manual, 2)
                    .unwrap();
            }
            assert!(d.remaining_needs().unwrap().is_empty());
        }
        let reply = handle_remove_found(&db, "found:7:headhunter", &name_of).unwrap();
        assert!(reply.content.ends_with("It's back on **7**'s wishlist."));
        assert!(reply.refresh_list);
        let d = lock_db(&db);
        let needs = d.remaining_needs().unwrap();
        assert_eq!(needs.len(), 1);
        assert_eq!((needs[0].owner_id, needs[0].remaining), (7, 2));
        assert_eq!(d.recent_found(10).unwrap().len(), 1);
    }

    #[test]
    fn long_names_keep_the_finder_in_the_choice() {
        let db = db();
        lock_db(&db).add_drop(7, &"x".repeat(300)).unwrap();
        let c = remove_found_choices(&db, "", &name_of).unwrap();
        assert_eq!(c[0].0.chars().count(), MAX_LABEL);
        assert!(c[0].0.ends_with(" UTC") && c[0].0.contains(" \u{b7} 7 \u{b7} "));
    }

    #[test]
    fn setup_messages() {
        assert_eq!(
            refresh_message(Ok(Some(480))).unwrap(),
            "Loaded 480 uniques."
        );
        let down: Error = Box::new(CatalogError("down".into()));
        assert_eq!(
            refresh_message(Err(down)).unwrap(),
            "Couldn't load the unique list \u{2014} kept the existing one."
        );
        let other: Error = "db broke".into();
        assert!(refresh_message(Err(other)).is_err());
        assert_eq!(
            icons_message(3, &[]),
            "Done \u{2014} uploaded 3 new icon(s)."
        );
        assert_eq!(
            icons_message(0, &["a".to_string(), "b".to_string()]),
            "a\nb"
        );
    }
}
